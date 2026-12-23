// Run the upstream fzf and fzy scorers on complete lists. The Rust driver
// supplies the same queries and sample counts as for the Rust libraries.
package main

/*
#cgo CFLAGS: -I${SRCDIR}/../target/fzy/src -std=c99 -funsigned-char -O3
#include "match.c"

// Cross the Go/C boundary once per term, not once per candidate.
// Each string in paths is NUL terminated. Offsets from fzy are bytes.
static void score_list(const char *paths, int n, const char *term,
                       double *scores, size_t *positions) {
    size_t width = strlen(term);
    for (int i = 0; i < n; i++, paths += strlen(paths)+1) {
        if (scores[i] == SCORE_MIN) continue;
        if (!has_match(term, paths)) scores[i] = SCORE_MIN;
        else if (positions) scores[i] += match_positions(term, paths, positions+i*width);
        else scores[i] += match(term, paths);
    }
}
*/
import "C"

import (
	"bytes"
	"cmp"
	"fmt"
	"math"
	"os"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
	"unsafe"

	"github.com/junegunn/fzf/src/algo"
	"github.com/junegunn/fzf/src/util"
)

type row struct {
	index int
	score float64
}

func fzf(paths [][]byte) func(string, [][]int) []row {
	algo.Init("path")
	slab := util.MakeSlab(100*1024, 2048)
	fields := make([]util.Chars, len(paths))
	for i, path := range paths {
		fields[i] = util.ToChars(path)
	}
	rows := make([]row, 0, len(paths))
	return func(query string, hits [][]int) []row {
		rows = rows[:0]
		words := strings.Fields(query)
		terms := make([][]rune, len(words))
		normalize := make([]bool, len(words))
		for j, word := range words {
			terms[j] = []rune(word)
			normalize[j] = word == string(algo.NormalizeRunes(terms[j]))
		}
	field:
		for i := range fields {
			total := 0
			for j, term := range terms {
				m, pos := algo.FuzzyMatchV2(false, normalize[j], true, &fields[i], term, hits != nil, slab)
				if m.Start < 0 {
					continue field
				}
				total += m.Score
				if hits != nil {
					hits[i] = append(hits[i], (*pos)...)
				}
			}
			rows = append(rows, row{i, float64(total)})
		}
		return rows
	}
}

func fzy(paths [][]byte) func(string, [][]int) []row {
	for _, path := range paths {
		if len(path) > C.MATCH_MAX_LEN || bytes.IndexByte(path, 0) >= 0 {
			panic("invalid path for fzy")
		}
	}
	packed := append(bytes.Join(paths, []byte{0}), 0)
	scores := make([]float64, len(paths))
	rows := make([]row, 0, len(paths))
	return func(query string, hits [][]int) []row {
		clear(scores)
		for _, term := range strings.Fields(query) {
			var offsets []C.size_t
			if hits != nil {
				offsets = make([]C.size_t, len(paths)*len(term))
			}
			needle := append([]byte(term), 0)
			C.score_list((*C.char)(unsafe.Pointer(&packed[0])), C.int(len(paths)),
				(*C.char)(unsafe.Pointer(&needle[0])), (*C.double)(&scores[0]), unsafe.SliceData(offsets))
			if hits != nil {
				for i, score := range scores {
					if math.IsInf(score, -1) {
						continue
					}
					for _, b := range offsets[i*len(term) : (i+1)*len(term)] {
						// Each UTF-8 byte in a match belongs to one source scalar.
						for b > 0 && !utf8.RuneStart(paths[i][b]) {
							b--
						}
						hits[i] = append(hits[i], utf8.RuneCount(paths[i][:b]))
					}
				}
			}
		}
		rows = rows[:0]
		for i, score := range scores {
			if !math.IsInf(score, -1) {
				rows = append(rows, row{i, score})
			}
		}
		return rows
	}
}

func number(arg string) int {
	n, err := strconv.Atoi(arg)
	if err != nil {
		panic(err)
	}
	return n
}

func main() {
	runtime.GOMAXPROCS(1)
	data, err := os.ReadFile(os.Args[2])
	if err != nil {
		panic(err)
	}
	paths := bytes.Split(bytes.TrimSuffix(data, []byte{'\n'}), []byte{'\n'})
	for i, path := range paths {
		paths[i] = bytes.TrimSuffix(path, []byte{'\r'})
	}
	engines := map[string]func([][]byte) func(string, [][]int) []row{"fzf": fzf, "fzy": fzy}
	score := engines[os.Args[1]](paths)
	rounds, passes := number(os.Args[3]), number(os.Args[4])
	for q, query := range os.Args[5:] {
		rank := func(hits [][]int) []row {
			rows := score(query, hits)
			slices.SortFunc(rows, func(a, b row) int {
				if c := cmp.Compare(b.score, a.score); c != 0 {
					return c
				}
				return cmp.Compare(a.index, b.index)
			})
			return rows
		}
		warm := rank(nil)
		if rounds == 0 {
			saved := slices.Clone(warm)
			hits := make([][]int, len(paths))
			rows := rank(hits)
			if !slices.Equal(saved, rows) {
				panic("highlight scores differ")
			}
			for _, r := range rows {
				fmt.Print(q, " ", r.index, " ", r.score)
				for _, p := range hits[r.index] {
					fmt.Print(" ", p)
				}
				fmt.Println()
			}
			continue
		}
		times := make([]int64, rounds)
		for r := range times {
			start := time.Now()
			for range passes {
				rank(nil)
			}
			times[r] = time.Since(start).Nanoseconds()
		}
		slices.Sort(times)
		fmt.Println(float64(times[rounds/2])/float64(passes), len(warm))
	}
	if rounds > 0 {
		status, _ := os.ReadFile("/proc/self/status")
		for _, line := range strings.Split(string(status), "\n") {
			if strings.HasPrefix(line, "VmHWM:") {
				fmt.Println(strings.Fields(line)[1])
				return
			}
		}
		fmt.Println(0)
	}
}
