//! Performance baseline harness (M4, D030).
//!
//! This test is `#[ignore]`d so `cargo test --workspace` stays fast and makes
//! no timing assertions. Run it explicitly to record numbers:
//!
//! ```sh
//! cargo test -p octo-cli --test baseline -- --ignored --nocapture
//! ```
//!
//! It reports min/median/mean wall time for `check`, `emit --emit=ll`, `build`
//! (cache disabled / warm cache), and `run` (cache disabled / warm cache)
//! measured by spawning the built `octo` binary on `examples/fib.octo`.
//! Numbers are environment-dependent; record them with the host and date in
//! `docs/benchmarks.md`. Warm runs exercise the native executable cache (D030).

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

const SAMPLES: usize = 9;
const FIXTURE: &str = "examples/fib.octo";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn octo() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo"));
    command.current_dir(repo_root());
    command.env_remove("OCTO_RUNTIME");
    command.env_remove("OCTO_CACHE");
    command
}

#[derive(Debug, Clone, Copy)]
struct Stats {
    min_ms: f64,
    median_ms: f64,
    mean_ms: f64,
}

fn stats(mut samples: Vec<Duration>) -> Stats {
    assert_eq!(samples.len(), SAMPLES);
    samples.sort();
    let min = samples[0].as_secs_f64() * 1000.0;
    let median = samples[samples.len() / 2].as_secs_f64() * 1000.0;
    let mean = samples.iter().map(|d| d.as_secs_f64()).sum::<f64>() / samples.len() as f64 * 1000.0;
    Stats {
        min_ms: min,
        median_ms: median,
        mean_ms: mean,
    }
}

fn measure(label: &str, mut command_for: impl FnMut() -> Command) -> Stats {
    let mut durations = Vec::with_capacity(SAMPLES);
    for sample in 0..SAMPLES {
        let started = Instant::now();
        let output = command_for()
            .output()
            .unwrap_or_else(|error| panic!("{label} sample {sample} failed to spawn: {error}"));
        durations.push(started.elapsed());
        assert!(
            output.status.success(),
            "{label} sample {sample} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stats = stats(durations);
    println!(
        "{label:<12} min={:7.2} median={:7.2} mean={:7.2} ms",
        stats.min_ms, stats.median_ms, stats.mean_ms
    );
    stats
}

#[test]
#[ignore = "performance baseline; run with --ignored --nocapture"]
fn baseline_check_emit_build_run_latencies() {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("octo-baseline-{}-{counter}", std::process::id()));
    fs::create_dir_all(&dir).expect("create baseline temp dir");
    let cache = dir.join("cache");

    println!("octo baseline: fixture={FIXTURE} samples={SAMPLES}");

    measure("check", || {
        let mut command = octo();
        command.args(["check", FIXTURE]);
        command
    });

    measure("emit-ir", || {
        let mut command = octo();
        command.args(["emit", FIXTURE, "--emit=ll"]);
        command
    });

    measure("build-cold", || {
        let output_path = dir.join(format!(
            "cold-{}",
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let mut command = octo();
        command
            .env("OCTO_CACHE", "0")
            .args(["build", FIXTURE, "-o"])
            .arg(output_path);
        command
    });

    // Warm the cache once, then measure warm cache-hit builds to distinct
    // output paths (the compile/link is skipped; the cached file is copied).
    let warmup_path = dir.join("warmup");
    let warmup = octo()
        .env("OCTO_CACHE_DIR", &cache)
        .args(["build", FIXTURE, "-o"])
        .arg(&warmup_path)
        .output()
        .expect("baseline warmup starts");
    assert!(
        warmup.status.success(),
        "baseline warmup failed:\n{}",
        String::from_utf8_lossy(&warmup.stderr)
    );

    measure("build-warm", || {
        let output_path = dir.join(format!(
            "warm-{}",
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let mut command = octo();
        command
            .env("OCTO_CACHE_DIR", &cache)
            .args(["build", FIXTURE, "-o"])
            .arg(output_path);
        command
    });

    measure("run-cold", || {
        let mut command = octo();
        command.env("OCTO_CACHE", "0").args(["run", FIXTURE]);
        command
    });

    // `run` on the warm cache executes the cached executable directly.
    measure("run-warm", || {
        let mut command = octo();
        command.env("OCTO_CACHE_DIR", &cache).args(["run", FIXTURE]);
        command
    });

    let _ = fs::remove_dir_all(&dir);
}
