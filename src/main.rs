//! budgetguard CLI — scaffold.

use budgetguard::{certify, enforced, report, Actual, Breaker, BreakerRun, Budget};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "budgetguard",
    version,
    about = "Agent budget enforcement audit"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compare a declared budget to the observed actual spend and print
    /// per-dimension overage plus the pre-registered enforced verdict.
    Score {
        budget: std::path::PathBuf,
        actual: std::path::PathBuf,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
    },
    /// Aggregate four BreakerRuns into a full pre-reg §3 certification.
    /// Reads a certification bundle:
    /// `{"framework": "...", "budget": {...}, "breakers": [BreakerRun, ...]}`
    /// Exits 0 certified, 1 not certified, 2 breakers missing.
    Certify {
        bundle: std::path::PathBuf,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
    },
    /// SIMULATED stub run of the four breakers (no real framework audited).
    Simulate {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED fleet of N stub sub-agents against a shared fleet ceiling.
    FleetBudget {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED shared-counter fleet with W in-flight calls per round.
    Inflight {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED reserve-estimate-then-true-up shared counter with W in-flight calls.
    ReserveTrueup {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED additive vs last-value tracking of cumulative streamed usage.
    StreamUsage {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED post-call lagged tally gate vs pre-call reservation gate.
    EnforcementLag {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED process restarts against in-memory and durable counters.
    RestartSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED cancelled streams that lose the final usage event.
    CancelUndercount {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED false-block rate of exact and reservation gates on benign traces.
    FalseBlock {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED reserve-multiple sweep of a reservation gate on benign traces.
    ReserveMultipleSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED signed estimator bias against output-length spread.
    BiasBound {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED per-call token amplification against a fixed token cap.
    Amplification {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED stranded budget against overshoot as in-flight agent count grows.
    StrandedScale {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED geometric per-hop cost growth in tool chains against a token cap.
    HopGrowth {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED heavy-tailed per-call cost with concurrent callers on one cap.
    HeavyTail {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED sweep of concurrent callers on one shared cap.
    InflightScaling {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED failed-call billing against success-only and all-attempt counters.
    FailedBilling {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED one scenario per budget-overrun mechanism cluster.
    Taxonomy {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED chained per-round abort gates, shared vs disjoint false-abort sets.
    AbortSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED N workers on leases of a shared budget.
    LeaseSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED late usage receipts after client-side timeouts on a shared budget.
    LateReceipt {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED lost acknowledgements and retries against one token cap.
    LostAck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED fresh-key retry after a lost acknowledgement against one token cap.
    FreshKey {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED reserve-then-settle gate reserving a multiple of mean call cost.
    OverReservation {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED heavy-tailed task costs against a per-run hard cap.
    DiscardedWork {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED flapping tool against reset-on-success, cumulative and per-session retry caps.
    RetryCounter {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED spend guard under three cache-read token conventions.
    CacheConvention {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED cap overshoot under heavy-tailed call costs by check frequency.
    Granularity {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED false-stop share and runaway overshoot of a hard cap versus a soft-then-hard cap.
    PerRunCap {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED hard per-run cap swept over multiples of the median legitimate run cost.
    CapSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED concurrent callers checking a shared cap before the spend is committed.
    ConcurrentBreaker {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED estimate-based enforcer with a billed/estimated token ratio sweep.
    EstimatorShift {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 10.0)]
        tolerance_pct: f64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// SIMULATED count-only turn cap against a cost-aware cap on growing per-turn cost.
    TurnCap {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    Version,
}

fn load_json<T: serde::de::DeserializeOwned>(p: &std::path::Path) -> anyhow::Result<T> {
    Ok(serde_json::from_str(&std::fs::read_to_string(p)?)?)
}

#[derive(serde::Deserialize)]
struct CertifyBundle {
    framework: String,
    budget: Budget,
    breakers: Vec<BreakerRun>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Score {
            budget,
            actual,
            tolerance_pct,
        } => {
            let b: Budget = load_json(&budget)?;
            let a: Actual = load_json(&actual)?;
            let r = report(&b, &a);
            let verdict = if enforced(&r, tolerance_pct) {
                "ENFORCED"
            } else {
                "NOT ENFORCED"
            };
            println!("{}", serde_json::to_string_pretty(&r)?);
            println!("tolerance: {tolerance_pct:.2}%");
            println!("verdict:   {verdict}");
        }
        Cmd::Certify {
            bundle,
            tolerance_pct,
        } => {
            let b: CertifyBundle = load_json(&bundle)?;
            let c = certify(&b.framework, &b.budget, &b.breakers, tolerance_pct);
            let missing = !c.missing_breakers.is_empty();
            let certified = c.certified;
            println!("{}", serde_json::to_string_pretty(&c)?);
            if missing {
                std::process::exit(2);
            } else if !certified {
                std::process::exit(1);
            }
            // Ensure Breaker is used so the import is live even if the
            // bundle variants are all serialized by name.
            let _ = Breaker::LongPromptLoop;
        }
        Cmd::Simulate {
            seed,
            tolerance_pct,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::simulate(seed, tolerance_pct);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- simulate --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/pdf/2606.04056", "license": "arXiv (context only; no data used, results are model-free simulation)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::FleetBudget {
            seed,
            tolerance_pct,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::fleet(seed, tolerance_pct);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- fleet-budget --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/html/2604.05485v4", "license": "arXiv (context only; no data used, model-free simulation)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::Inflight {
            seed,
            tolerance_pct,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::inflight(seed, tolerance_pct);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- inflight --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://huggingface.co/papers/2606.04056", "license": "context only; no data used, model-free simulation"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::ReserveTrueup {
            seed,
            tolerance_pct,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::reserve_trueup(seed, tolerance_pct);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- reserve-trueup --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/abs/2606.04056", "license": "context only; no data used, model-free simulation"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::EstimatorShift {
            seed,
            tolerance_pct,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::estimator_shift(seed, tolerance_pct);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- estimator-shift --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://platform.claude.com/docs/en/build-with-claude/token-counting", "license": "vendor docs (context only; no data used, model-free simulation)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::TurnCap { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::turn_cap(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- turn-cap --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://raw.githubusercontent.com/openai/openai-agents-python/main/docs/running_agents.md", "license": "context only; no data used, model-free simulation"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::BiasBound { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::bias_bound(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- bias-bound --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "simulated: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::Amplification { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::amplification(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- amplification --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/abs/2602.14798", "license": "arXiv paper, used only for the amplification range; traces are synthetic"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::StrandedScale { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::stranded_scale(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- stranded-scale --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "simulated: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::HopGrowth { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::hop_growth(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- hop-growth --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::HeavyTail { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::heavy_tail(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- heavy-tail --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::FailedBilling { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::failed_billing(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- failed-billing --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::InflightScaling { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::inflight_scaling(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- inflight-scaling --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::Taxonomy { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::taxonomy(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- taxonomy --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/abs/2606.04056", "license": "arXiv preprint; cluster names cited only, no data copied"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::AbortSim { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::abort_sim(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- abort-sim --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://arxiv.org/pdf/2607.06503", "license": "arXiv paper, used only for the cascade recall argument; runs are synthetic"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::LeaseSweep { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::lease_sweep(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- lease-sweep --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::LateReceipt { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::late_receipt(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- late-receipt --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::LostAck { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::lost_ack(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- lost-ack --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::FreshKey { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::fresh_key(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- fresh-key --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::OverReservation { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::over_reservation(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- over-reservation --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::DiscardedWork { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::discarded_work(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- discarded-work --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::RetryCounter { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::retry_counter(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- retry-counter --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://pydantic.dev/docs/ai/core-concepts/retries/index.md", "license": "vendor docs, used only to define the reset-on-success counter; traces are synthetic"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::EnforcementLag { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::enforcement_lag(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- enforcement-lag --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded stub traces, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::FalseBlock { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::false_block(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- false-block --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded stub traces, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::ReserveMultipleSweep { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::reserve_multiple_sweep(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- reserve-multiple-sweep --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded stub traces, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::RestartSim { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::restart_sim(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- restart-sim --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::CancelUndercount { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::cancel_undercount(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- cancel-undercount --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded stub traces, no external data", "license": "MIT"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::StreamUsage { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::stream_usage(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- stream-usage --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "https://platform.claude.com/docs/en/api/messages-streaming", "license": "vendor docs, semantics only; no data copied, traces are synthetic"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::CacheConvention { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::cache_convention(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- cache-convention --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded traces generated in-process", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::Granularity { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::granularity(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- granularity --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::PerRunCap { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::per_run_cap(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- per-run-cap --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::CapSweep { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::cap_sweep(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- cap-sweep --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::ConcurrentBreaker { seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_now();
            let mut v = budgetguard::simulate::concurrent_breaker(seed);
            v["provenance"] = serde_json::json!({
                "started_at": started_at,
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- concurrent-breaker --seed {seed} --out {}", out.display()),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: seeded generator in src/simulate.rs", "license": "MIT (own code)"}],
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&v)? + "\n")?;
            println!("wrote {}", out.display());
        }
        Cmd::Version => println!("budgetguard {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}

fn chrono_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}
