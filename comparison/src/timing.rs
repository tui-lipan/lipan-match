//! One engine per process so peak RSS includes only its own prepared fields.
//! All timers start after loading the corpus and stop before printing results.
use comparison::engines::{ENGINES, Engine, Scorer};
use comparison::queries::{EXTRA_QUERIES, QUERIES};
use std::hint::black_box;
use std::process::Command;
use std::time::Instant;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    values[values.len() / 2]
}

fn rss() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|line| line.starts_with("VmHWM:"))?
                .split_whitespace()
                .nth(1)?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

// Emit one time in ns and one match count per query, followed by peak KiB.
// The Go runner uses the same protocol and measures inside its process.
pub fn sample(args: &[String]) {
    let engine = ENGINES[args[0].parse::<usize>().unwrap()];
    let data = std::fs::read_to_string(&args[1]).unwrap();
    let paths: Vec<_> = data.lines().collect();
    let mut scorer = Scorer::new(engine, &paths);
    let mut rows = Vec::with_capacity(paths.len());
    let rounds = args[2].parse::<usize>().unwrap();
    let passes = args[3].parse::<usize>().unwrap();
    for query in &args[4..] {
        scorer.rank(query, &mut rows);
        let mut times = Vec::with_capacity(rounds);
        for _ in 0..rounds {
            let start = Instant::now();
            for _ in 0..passes {
                scorer.rank(black_box(query), &mut rows);
                black_box(&rows);
            }
            times.push(start.elapsed().as_nanos() as f64 / passes as f64);
        }
        println!("{} {}", median(times), rows.len());
    }
    println!("{}", rss());
}

struct Run {
    times: Vec<f64>,
    counts: Vec<usize>,
    rss: usize,
}

fn run(i: usize, large: bool, queries: &[&str]) -> Run {
    let (path, rounds, passes) = if large {
        ("target/diverse.txt", 1, 1)
    } else {
        ("paths.txt", 31, 10)
    };
    let engine = ENGINES[i];
    let output = if engine.native() {
        engine.run_native(path, queries, rounds, passes)
    } else {
        let child = Command::new(std::env::current_exe().unwrap())
            .arg("--sample")
            .arg(i.to_string())
            .arg(path)
            .arg(rounds.to_string())
            .arg(passes.to_string())
            .args(queries)
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{engine:?}: {}",
            String::from_utf8_lossy(&child.stderr)
        );
        String::from_utf8(child.stdout).unwrap()
    };
    let mut lines = output.lines();
    let (times, counts) = queries
        .iter()
        .map(|_| {
            let (ns, n) = lines.next().unwrap().split_once(' ').unwrap();
            (ns.parse::<f64>().unwrap(), n.parse::<usize>().unwrap())
        })
        .unzip();
    let rss = lines.next().unwrap().parse().unwrap();
    assert!(lines.next().is_none());
    Run { times, counts, rss }
}

pub fn time(large: bool) {
    if large {
        let data = std::fs::read_to_string("target/diverse.txt")
            .expect("run python3 diverse.py > target/diverse.txt from comparison/");
        assert_eq!(
            data.lines().count(),
            59_553,
            "incomplete six-repository corpus"
        );
    }
    let labels: Vec<_> = if large {
        QUERIES.into_iter().chain(EXTRA_QUERIES).collect()
    } else {
        include_str!("../queries.tsv")
            .lines()
            .map(|line| line.split('\t').nth(1).unwrap())
            .collect()
    };
    let mut queries = vec![];
    let mut groups = vec![];
    for label in &labels {
        let start = queries.len();
        if large {
            queries.extend(
                label
                    .char_indices()
                    .map(|(i, c)| label[..i + c.len_utf8()].trim_end()),
            );
        } else {
            queries.push(*label);
        }
        groups.push(start..queries.len());
    }
    let mut runs: [Vec<Run>; ENGINES.len()] = std::array::from_fn(|_| vec![]);
    let processes = if large { 3 } else { 5 };
    for round in 0..processes {
        for turn in 0..ENGINES.len() {
            let i = (round + turn) % ENGINES.len();
            eprintln!("{} {}/{}", ENGINES[i].name(), round + 1, processes);
            let result = run(i, large, &queries);
            if let Some(first) = runs[i].first() {
                assert_eq!(first.counts, result.counts);
            }
            runs[i].push(result);
        }
    }
    let (unit, divisor) = if large { ("ms", 1e6) } else { ("µs", 1e3) };
    println!(
        "| Query | {} |\n|---|{}",
        ENGINES.map(Engine::name).join(" | "),
        "---:|".repeat(ENGINES.len())
    );
    let mut totals = [0.0; ENGINES.len()];
    for (label, range) in labels.iter().zip(groups) {
        print!("| `{label}` |");
        for (i, samples) in runs.iter().enumerate() {
            let t = median(
                samples
                    .iter()
                    .map(|r| r.times[range.clone()].iter().sum::<f64>())
                    .collect(),
            ) / divisor;
            totals[i] += t;
            print!(" {t:.2} {unit} |");
        }
        println!();
    }
    let aggregate = if large {
        "Sum of medians"
    } else {
        "Mean per query"
    };
    println!("\n| Engine | {aggregate} | Total rows | Peak RSS (KiB) |\n|---|---:|---:|---:|");
    for (i, samples) in runs.iter().enumerate() {
        let value = if large {
            totals[i]
        } else {
            totals[i] / labels.len() as f64
        };
        let count = samples[0].counts.iter().sum::<usize>();
        let rss = median(samples.iter().map(|r| r.rss as f64).collect());
        println!(
            "| {} | {value:.2} {unit} | {count} | {rss} |",
            ENGINES[i].name()
        );
    }
}
