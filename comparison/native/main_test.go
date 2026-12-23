package main

import (
	"slices"
	"testing"
)

func TestUnicodeTerms(t *testing.T) {
	paths := [][]byte{[]byte("é/汉语.txt"), []byte("é/汉语"), []byte("txt")}
	for name, score := range map[string]func(string, [][]int) []row{"fzf": fzf(paths), "fzy": fzy(paths)} {
		ranked := slices.Clone(score("汉语 txt", nil))
		hits := make([][]int, len(paths))
		withPositions := score("汉语 txt", hits)
		if len(ranked) != 1 || ranked[0].index != 0 || !slices.Equal(ranked, withPositions) {
			t.Fatalf("%s: ranked %v, with positions %v", name, ranked, withPositions)
		}
		slices.Sort(hits[0])
		if !slices.Equal(slices.Compact(hits[0]), []int{2, 3, 5, 6, 7}) {
			t.Errorf("%s: wrong scalar offsets %v", name, hits[0])
		}
	}
}
