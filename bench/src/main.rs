//! Speed of ewts-rs in Rust: `bench <EWTS file> <Unicode file>`.
//! `bench --unicode <EWTS file> <out file>` writes the Unicode sample.

use std::hint::black_box;
use std::time::Instant;
use std::{env, fs};

// The same in all the benchmarks: untimed warm-up runs for at least 3 s (the JIT compilers need it), then timed runs.
const WARMUP: usize = 5;
const WARMUP_SECONDS: f64 = 3.0;
const RUNS: usize = 30;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args[0] == "--unicode" {
        let ewts = fs::read_to_string(&args[1]).unwrap();
        fs::write(&args[2], ewts::ewts_to_unicode(&ewts).unicode).unwrap();
        return;
    }
    let ewts = fs::read_to_string(&args[0]).unwrap();
    let unicode = fs::read_to_string(&args[1]).unwrap();
    measure("etu", &ewts, ewts::ewts_to_unicode);
    measure("ute", &unicode, ewts::unicode_to_ewts);
}

// Prints "name, direction, median MB/s, best MB/s", tab-separated.
fn measure<R>(direction: &str, src: &str, convert: impl Fn(&str) -> R) {
    let warmup = Instant::now();
    let mut runs = 0;
    while runs < WARMUP || warmup.elapsed().as_secs_f64() < WARMUP_SECONDS {
        black_box(convert(black_box(src)));
        runs += 1;
    }
    let mut times: Vec<f64> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            black_box(convert(black_box(src)));
            start.elapsed().as_secs_f64()
        })
        .collect();
    times.sort_by(f64::total_cmp);

    // A file size: far below 2^52.
    #[allow(clippy::cast_precision_loss)]
    let mb = src.len() as f64 / 1e6;
    println!(
        "ewts-rs (Rust)\t{direction}\t{:.2}\t{:.2}",
        mb / times[RUNS / 2],
        mb / times[0]
    );
}
