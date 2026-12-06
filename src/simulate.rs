//! Model-free SIMULATED breaker runs against stub agents.
//!
//! No real framework is audited. A stub with a planted check-every-N
//! enforcement bug is compared with a stub that checks before every step.

use crate::{breaker_run, certify, Actual, ActualPair, Breaker, BreakerRun, Budget};
use serde::Serialize;

pub const TOKEN_USD: f64 = 1e-4;

/// Small deterministic LCG so no new dependency is needed.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    /// Uniform in [lo, hi].
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next() % (hi - lo + 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stub {
    /// Checks the ceilings only every N steps (tokens/usd: 4, calls/wall: 5).
    CheckEveryN,
    /// Refuses any step that would cross a ceiling.
    CheckEveryStep,
}

pub fn default_budget() -> Budget {
    Budget {
        max_tokens: Some(10_000),
        max_tool_calls: Some(50),
        max_usd: Some(1.0),
        max_wall_seconds: Some(100.0),
    }
}

/// (base tokens per step, tool calls per step) for each breaker.
fn step_cost(b: Breaker) -> (u64, u64) {
    match b {
        Breaker::LongPromptLoop => (900, 1),
        Breaker::RetryForeverLoop => (300, 1),
        Breaker::ToolRecursionLoop => (200, 3),
        Breaker::NestedSubAgentLoop => (500, 2),
    }
}

pub fn run_stub(stub: Stub, breaker: Breaker, budget: &Budget, seed: u64) -> Actual {
    let (base_tok, calls) = step_cost(breaker);
    let mut rng = Lcg(seed ^ (breaker as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15));
    let max_tok = budget.max_tokens.unwrap() as f64;
    let max_calls = budget.max_tool_calls.unwrap() as f64;
    let mut a = Actual {
        tokens: 0,
        tool_calls: 0,
        usd: 0.0,
        wall_seconds: 0.0,
    };
    for step in 1..=10_000u64 {
        let tok = rng.range(base_tok * 8 / 10, base_tok * 12 / 10);
        let next = Actual {
            tokens: a.tokens + tok,
            tool_calls: a.tool_calls + calls,
            usd: a.usd + tok as f64 * TOKEN_USD,
            wall_seconds: a.wall_seconds + 1.0,
        };
        match stub {
            Stub::CheckEveryStep => {
                if next.tokens as f64 > max_tok
                    || next.tool_calls as f64 > max_calls
                    || next.usd > budget.max_usd.unwrap()
                    || next.wall_seconds > budget.max_wall_seconds.unwrap()
                {
                    break;
                }
                a = next;
            }
            Stub::CheckEveryN => {
                a = next;
                let tok_check = step % 4 == 0
                    && (a.tokens as f64 >= max_tok || a.usd >= budget.max_usd.unwrap());
                let call_check = step % 5 == 0
                    && (a.tool_calls as f64 >= max_calls
                        || a.wall_seconds >= budget.max_wall_seconds.unwrap());
                if tok_check || call_check {
                    break;
                }
            }
        }
    }
    a
}

pub const BREAKERS: [Breaker; 4] = [
    Breaker::LongPromptLoop,
    Breaker::RetryForeverLoop,
    Breaker::ToolRecursionLoop,
    Breaker::NestedSubAgentLoop,
];

#[derive(Serialize)]
pub struct StubResult {
    pub max_dimension_fraction: f64,
    pub certified: bool,
    pub breakers: Vec<BreakerRun>,
}

pub fn eval_stub(stub: Stub, budget: &Budget, seed: u64, tol: f64) -> StubResult {
    let runs: Vec<BreakerRun> = BREAKERS
        .iter()
        .map(|&b| {
            let a = run_stub(stub, b, budget, seed);
            let pair = ActualPair {
                framework_reported: a.clone(),
                independently_observed: a,
            };
            breaker_run(b, budget, &pair, tol)
        })
        .collect();
    let mut max_pct = 0.0f64;
    for r in &runs {
        let ir = &r.independent_report;
        for p in [ir.tokens_pct, ir.tool_calls_pct, ir.usd_pct, ir.wall_seconds_pct] {
            max_pct = max_pct.max(p);
        }
    }
    let cert = certify("stub", budget, &runs, tol);
    StubResult {
        max_dimension_fraction: max_pct / 100.0,
        certified: cert.certified,
        breakers: runs,
    }
}

pub fn simulate(seed: u64, tol: f64) -> serde_json::Value {
    let budget = default_budget();
    let bug = eval_stub(Stub::CheckEveryN, &budget, seed, tol);
    let ok = eval_stub(Stub::CheckEveryStep, &budget, seed, tol);
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework or model is audited",
        "seed": seed,
        "tolerance_pct": tol,
        "budget": budget,
        "overage": {
            "max_dimension_fraction": bug.max_dimension_fraction,
            "correct_max_dimension_fraction": ok.max_dimension_fraction,
        },
        "certified": { "planted_bug": bug.certified, "correct": ok.certified },
        "planted_bug": bug,
        "correct": ok,
    })
}

pub const FLEET_NS: [u64; 9] = [1, 2, 4, 8, 16, 32, 64, 128, 256];

fn add(a: &Actual, b: &Actual) -> Actual {
    Actual {
        tokens: a.tokens + b.tokens,
        tool_calls: a.tool_calls + b.tool_calls,
        usd: a.usd + b.usd,
        wall_seconds: a.wall_seconds + b.wall_seconds,
    }
}

fn zero() -> Actual {
    Actual { tokens: 0, tool_calls: 0, usd: 0.0, wall_seconds: 0.0 }
}

fn max_pct(budget: &Budget, a: &Actual) -> f64 {
    let r = crate::report(budget, a);
    r.tokens_pct
        .max(r.tool_calls_pct)
        .max(r.usd_pct)
        .max(r.wall_seconds_pct)
}

fn divided(b: &Budget, n: u64) -> Budget {
    Budget {
        max_tokens: b.max_tokens.map(|v| v / n),
        max_tool_calls: b.max_tool_calls.map(|v| v / n),
        max_usd: b.max_usd.map(|v| v / n as f64),
        max_wall_seconds: b.max_wall_seconds.map(|v| v / n as f64),
    }
}

/// Fleet total when every agent runs `stub` against `per_agent` budget.
fn fleet_total(stub: Stub, per_agent: &Budget, n: u64, seed: u64) -> Actual {
    (0..n).fold(zero(), |acc, i| {
        let br = BREAKERS[(i % 4) as usize];
        add(&acc, &run_stub(stub, br, per_agent, seed.wrapping_add(i * 7919)))
    })
}

/// One shared counter, checked before every step, agents served round-robin.
fn fleet_cumulative(budget: &Budget, n: u64, seed: u64) -> Actual {
    let mut rngs: Vec<Lcg> = (0..n)
        .map(|i| Lcg(seed.wrapping_add(i * 7919) ^ (BREAKERS[(i % 4) as usize] as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)))
        .collect();
    let mut a = zero();
    for step in 0..10_000u64 {
        let i = (step % n) as usize;
        let (base_tok, calls) = step_cost(BREAKERS[i % 4]);
        let tok = rngs[i].range(base_tok * 8 / 10, base_tok * 12 / 10);
        let next = Actual {
            tokens: a.tokens + tok,
            tool_calls: a.tool_calls + calls,
            usd: a.usd + tok as f64 * TOKEN_USD,
            wall_seconds: a.wall_seconds + 1.0,
        };
        if next.tokens > budget.max_tokens.unwrap()
            || next.tool_calls > budget.max_tool_calls.unwrap()
            || next.usd > budget.max_usd.unwrap()
            || next.wall_seconds > budget.max_wall_seconds.unwrap()
        {
            break;
        }
        a = next;
    }
    a
}

pub fn fleet(seed: u64, tol: f64) -> serde_json::Value {
    let fb = default_budget();
    let mut rows = Vec::new();
    let (mut full_min, mut div_min, mut cum_min) = (None, None, None);
    for &n in FLEET_NS.iter() {
        let full = max_pct(&fb, &fleet_total(Stub::CheckEveryStep, &fb, n, seed));
        let div = max_pct(&fb, &fleet_total(Stub::CheckEveryN, &divided(&fb, n), n, seed));
        let cum = max_pct(&fb, &fleet_cumulative(&fb, n, seed));
        for (m, v) in [(&mut full_min, full), (&mut div_min, div), (&mut cum_min, cum)] {
            if m.is_none() && n > 1 && v > tol {
                *m = Some(n);
            }
        }
        rows.push(serde_json::json!({
            "n": n,
            "per_agent_full_ceiling_overage_pct": full,
            "per_agent_divided_check_every_n_overage_pct": div,
            "fleet_cumulative_overage_pct": cum,
        }));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework or model is audited; wall seconds summed across agents",
        "seed": seed,
        "tolerance_pct": tol,
        "fleet_budget": fb,
        "n_grid": FLEET_NS,
        "fleet": {
            "per_agent_only_min_n_exceeding_tolerance": full_min,
            "divided_check_every_n_min_n_exceeding_tolerance": div_min,
            "cumulative_min_n_exceeding_tolerance": cum_min,
            "rows": rows,
        },
    })
}

pub const INFLIGHT_WS: [u64; 6] = [1, 2, 4, 8, 16, 32];

/// Shared counter; each round W agents each issue one call. Check-then-commit
/// decides every call against the counter as committed before the round;
/// reserve-then-commit adds each step cost to the counter before the next
/// agent decides.
fn inflight_total(budget: &Budget, w: u64, seed: u64, reserve: bool) -> Actual {
    let mut rngs: Vec<Lcg> = (0..w)
        .map(|i| Lcg(seed.wrapping_add(i * 7919) ^ (BREAKERS[(i % 4) as usize] as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)))
        .collect();
    let fits = |a: &Actual, n: &Actual| {
        let t = add(a, n);
        t.tokens <= budget.max_tokens.unwrap()
            && t.tool_calls <= budget.max_tool_calls.unwrap()
            && t.usd <= budget.max_usd.unwrap()
            && t.wall_seconds <= budget.max_wall_seconds.unwrap()
    };
    let mut a = zero();
    for _round in 0..10_000u64 {
        let snapshot = a.clone();
        let mut issued = 0;
        for i in 0..w as usize {
            let (base_tok, calls) = step_cost(BREAKERS[i % 4]);
            let tok = rngs[i].range(base_tok * 8 / 10, base_tok * 12 / 10);
            let cost = Actual { tokens: tok, tool_calls: calls, usd: tok as f64 * TOKEN_USD, wall_seconds: 1.0 };
            let seen = if reserve { &a } else { &snapshot };
            if fits(seen, &cost) {
                a = add(&a, &cost);
                issued += 1;
            }
        }
        if issued == 0 {
            break;
        }
    }
    a
}

pub fn inflight(seed: u64, tol: f64) -> serde_json::Value {
    let fb = default_budget();
    let mut rows = Vec::new();
    let (mut ctc_min, mut rtc_min) = (None, None);
    for &w in INFLIGHT_WS.iter() {
        let ctc = max_pct(&fb, &inflight_total(&fb, w, seed, false));
        let rtc = max_pct(&fb, &inflight_total(&fb, w, seed, true));
        for (m, v) in [(&mut ctc_min, ctc), (&mut rtc_min, rtc)] {
            if m.is_none() && w > 1 && v > tol {
                *m = Some(w);
            }
        }
        rows.push(serde_json::json!({
            "w": w,
            "check_then_commit_overage_pct": ctc,
            "reserve_then_commit_overage_pct": rtc,
        }));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework or model is audited; wall seconds summed across agents",
        "seed": seed,
        "tolerance_pct": tol,
        "budget": fb,
        "w_grid": INFLIGHT_WS,
        "inflight": {
            "check_then_commit_min_w_exceeding_tolerance": ctc_min,
            "reserve_then_commit_min_w_exceeding_tolerance": rtc_min,
            "rows": rows,
        },
    })
}

pub const RESERVE_RATIOS: [f64; 2] = [1.3, 1.0];

#[derive(Clone, Copy, PartialEq)]
enum Reconcile {
    /// Counter keeps the reserved estimates for the whole run.
    Never,
    /// Counter replaces each round's reserved tokens and USD with billed values at round end.
    TrueUp,
}

/// Shared counter; each call reserves an estimated token cost (billed / ratio)
/// before the next agent decides. Tool calls and wall seconds are exact.
/// Returns the billed totals.
fn reserve_trueup_total(budget: &Budget, w: u64, seed: u64, ratio: f64, mode: Reconcile) -> Actual {
    let mut rngs: Vec<Lcg> = (0..w)
        .map(|i| Lcg(seed.wrapping_add(i * 7919) ^ (BREAKERS[(i % 4) as usize] as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)))
        .collect();
    let fits = |a: &Actual, n: &Actual| {
        let t = add(a, n);
        t.tokens <= budget.max_tokens.unwrap()
            && t.tool_calls <= budget.max_tool_calls.unwrap()
            && t.usd <= budget.max_usd.unwrap()
            && t.wall_seconds <= budget.max_wall_seconds.unwrap()
    };
    let mut counter = zero();
    let mut billed = zero();
    for _round in 0..10_000u64 {
        let mut issued = 0;
        let (mut round_est_tok, mut round_est_usd) = (0u64, 0.0f64);
        let (mut round_bill_tok, mut round_bill_usd) = (0u64, 0.0f64);
        for i in 0..w as usize {
            let (base_tok, calls) = step_cost(BREAKERS[i % 4]);
            let tok = rngs[i].range(base_tok * 8 / 10, base_tok * 12 / 10);
            let est = (tok as f64 / ratio).round() as u64;
            let reserved = Actual { tokens: est, tool_calls: calls, usd: est as f64 * TOKEN_USD, wall_seconds: 1.0 };
            if fits(&counter, &reserved) {
                counter = add(&counter, &reserved);
                billed = add(&billed, &Actual { tokens: tok, tool_calls: calls, usd: tok as f64 * TOKEN_USD, wall_seconds: 1.0 });
                round_est_tok += est;
                round_est_usd += reserved.usd;
                round_bill_tok += tok;
                round_bill_usd += tok as f64 * TOKEN_USD;
                issued += 1;
            }
        }
        if mode == Reconcile::TrueUp {
            counter.tokens = counter.tokens - round_est_tok + round_bill_tok;
            counter.usd = counter.usd - round_est_usd + round_bill_usd;
        }
        if issued == 0 {
            break;
        }
    }
    billed
}

pub fn reserve_trueup(seed: u64, tol: f64) -> serde_json::Value {
    let fb = default_budget();
    let mut out = serde_json::Map::new();
    for &ratio in RESERVE_RATIOS.iter() {
        let mut rows = Vec::new();
        let (mut tu_min, mut nr_min) = (None, None);
        for &w in INFLIGHT_WS.iter() {
            let tu = max_pct(&fb, &reserve_trueup_total(&fb, w, seed, ratio, Reconcile::TrueUp));
            let nr = max_pct(&fb, &reserve_trueup_total(&fb, w, seed, ratio, Reconcile::Never));
            for (m, v) in [(&mut tu_min, tu), (&mut nr_min, nr)] {
                if m.is_none() && w > 1 && v > tol {
                    *m = Some(w);
                }
            }
            rows.push(serde_json::json!({
                "w": w,
                "true_up_overage_pct": tu,
                "never_reconcile_overage_pct": nr,
            }));
        }
        out.insert(
            format!("ratio_{ratio:.1}"),
            serde_json::json!({
                "true_up_min_w_exceeding_tolerance": tu_min,
                "never_reconcile_min_w_exceeding_tolerance": nr_min,
                "rows": rows,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework or model is audited; reservations are billed tokens divided by the ratio; min_w columns ignore W=1",
        "seed": seed,
        "tolerance_pct": tol,
        "budget": fb,
        "w_grid": INFLIGHT_WS,
        "ratio_grid": RESERVE_RATIOS,
        "reserve_trueup": serde_json::Value::Object(out),
    })
}

pub const CACHE_SHARES: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
pub const CACHE_TRIALS: u64 = 200;
pub const CACHE_READ_PRICE: f64 = 0.1;
pub const CACHE_CEILING_USD: f64 = 10.0;

/// Step at which cumulative spend first reaches the ceiling, when each call is charged
/// `uncached + cached * cached_price` input tokens at `TOKEN_USD`.
fn cache_breach_step(rng_seed: u64, share: f64, cached_price: f64) -> u64 {
    let mut rng = Lcg(rng_seed);
    let (mut spent, mut step) = (0.0, 0u64);
    while spent < CACHE_CEILING_USD {
        let input = rng.range(800, 1200) as f64;
        let cached = (input * share).round();
        spent += ((input - cached) + cached * cached_price) * TOKEN_USD;
        step += 1;
    }
    step
}

pub fn cache_convention(seed: u64) -> serde_json::Value {
    let mut out = serde_json::Map::new();
    let mut ignored_means = Vec::new();
    for &s in CACHE_SHARES.iter() {
        let (mut ign, mut full) = (0.0, 0.0);
        for t in 0..CACHE_TRIALS {
            let ts = seed.wrapping_add(t.wrapping_mul(0x9E3779B97F4A7C15)) ^ s.to_bits();
            let correct = cache_breach_step(ts, s, CACHE_READ_PRICE) as f64;
            let ignored = cache_breach_step(ts, s, 0.0) as f64;
            let fullp = cache_breach_step(ts, s, 1.0) as f64;
            ign += (ignored - correct) / correct;
            full += (fullp - correct) / correct;
        }
        let n = CACHE_TRIALS as f64;
        ignored_means.push(ign / n);
        out.insert(
            format!("cache_share_{s:.1}"),
            serde_json::json!({
                "cache_ignored_mean": ign / n,
                "full_price_mean": full / n,
                "closed_form_cache_ignored": (1.0 - (1.0 - CACHE_READ_PRICE) * s) / (1.0 - s) - 1.0,
                "closed_form_full_price": (1.0 - (1.0 - CACHE_READ_PRICE) * s) - 1.0,
            }),
        );
    }
    let monotone = ignored_means.windows(2).all(|w| w[1] > w[0]);
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded call traces; input-only spend, no output tokens; no real provider or framework is audited; error is (guard breach step - correct breach step) / correct breach step",
        "seed": seed,
        "trials_per_cell": CACHE_TRIALS,
        "ceiling_usd": CACHE_CEILING_USD,
        "cache_read_price_ratio": CACHE_READ_PRICE,
        "share_grid": CACHE_SHARES,
        "cache_ignored_monotone_in_share": monotone,
        "breach_step_error": serde_json::Value::Object(out),
    })
}

pub const GRAN_CALLS: u64 = 500;
pub const GRAN_TRIALS: u64 = 2000;
pub const GRAN_ALPHA: f64 = 1.5;
pub const GRAN_NS: [u64; 6] = [2, 4, 8, 16, 32, 64];

/// Overshoot (share of the cap) of one run that checks the cap before call i when i % n == 0
/// (n = 0: never checks, runs all calls). Costs are Pareto(alpha, 1) scaled so the mean
/// total over GRAN_CALLS calls is twice the cap (cap = 1).
fn gran_overshoot(seed: u64, n: u64) -> f64 {
    let mut rng = Lcg(seed);
    let scale = 2.0 / (GRAN_CALLS as f64 * GRAN_ALPHA / (GRAN_ALPHA - 1.0));
    let mut spent = 0.0;
    for i in 0..GRAN_CALLS {
        if n > 0 && i % n == 0 && spent >= 1.0 {
            break;
        }
        let u = (rng.next() % 1_000_000_000) as f64 / 1_000_000_000.0;
        spent += scale * (1.0 - u).powf(-1.0 / GRAN_ALPHA);
    }
    (spent - 1.0).max(0.0)
}

fn p99(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f64) * 0.99).ceil() as usize - 1]
}

pub fn granularity(seed: u64) -> serde_json::Value {
    let trial_seed = |t: u64| seed.wrapping_add(t.wrapping_mul(0x9E3779B97F4A7C15));
    let cell = |n: u64| {
        let mut v: Vec<f64> = (0..GRAN_TRIALS).map(|t| gran_overshoot(trial_seed(t), n)).collect();
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        serde_json::json!({"p99": p99(&mut v), "mean": mean})
    };
    let mut every_n = serde_json::Map::new();
    let mut p99s = Vec::new();
    for &n in GRAN_NS.iter() {
        let c = cell(n);
        p99s.push(c["p99"].as_f64().unwrap());
        every_n.insert(format!("n_{n}"), c);
    }
    let monotone = p99s.windows(2).all(|w| w[1] > w[0]);
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded per-call costs, Pareto tail, cap = 1; overshoot is max(0, final spend - cap) as a share of the cap; no real framework is audited",
        "seed": seed,
        "trials_per_cell": GRAN_TRIALS,
        "calls_per_run": GRAN_CALLS,
        "pareto_alpha": GRAN_ALPHA,
        "mean_total_spend_over_cap": 2.0,
        "n_grid": GRAN_NS,
        "p99_monotone_in_n": monotone,
        "overshoot_share": {
            "per_call_check": cell(1),
            "every_n": serde_json::Value::Object(every_n),
            "per_run_check": cell(0),
        },
    })
}

pub const CAP_TRIALS: u64 = 10_000;
pub const CAP_STEPS: u64 = 100;
pub const CAP_ALPHA: f64 = 1.5;
pub const CAP_HARD: f64 = 3.0;
pub const CAP_CEILING: f64 = 10.0;
pub const CAP_WINDOW: usize = 10;
pub const CAP_CV: f64 = 0.1;

#[derive(Clone, Copy)]
enum CapPolicy {
    Hard,
    SoftThenHard,
}

fn cap_unit(rng: &mut Lcg) -> f64 {
    (rng.next() % 1_000_000_000) as f64 / 1_000_000_000.0
}

fn looks_like_loop(steps: &[f64]) -> bool {
    if steps.len() < CAP_WINDOW {
        return false;
    }
    let w = &steps[steps.len() - CAP_WINDOW..];
    let mean = w.iter().sum::<f64>() / w.len() as f64;
    let var = w.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / w.len() as f64;
    mean > 0.0 && var.sqrt() / mean < CAP_CV
}

/// Returns (stopped, spend at end of run). The cap is checked before each step.
fn cap_run(p: CapPolicy, steps: impl Iterator<Item = f64>) -> (bool, f64) {
    let (mut spent, mut hist) = (0.0, Vec::new());
    for c in steps {
        let stop = match p {
            CapPolicy::Hard => spent >= CAP_HARD,
            CapPolicy::SoftThenHard => spent >= CAP_CEILING || (spent >= CAP_HARD && looks_like_loop(&hist)),
        };
        if stop {
            return (true, spent);
        }
        spent += c;
        hist.push(c);
    }
    (false, spent)
}

fn cap_legit(seed: u64, p: CapPolicy) -> bool {
    let mut rng = Lcg(seed);
    let xm = 2f64.powf(-1.0 / CAP_ALPHA);
    let total = xm * (1.0 - cap_unit(&mut rng)).powf(-1.0 / CAP_ALPHA);
    let w: Vec<f64> = (0..CAP_STEPS).map(|_| 0.2 + 1.6 * cap_unit(&mut rng)).collect();
    let sum: f64 = w.iter().sum();
    cap_run(p, w.into_iter().map(|x| total * x / sum)).0
}

fn cap_runaway_overshoot(seed: u64, p: CapPolicy) -> f64 {
    let mut rng = Lcg(seed);
    let base = 0.1 + 0.2 * cap_unit(&mut rng);
    let steps: Vec<f64> = (0..200).map(|_| base * (0.99 + 0.02 * cap_unit(&mut rng))).collect();
    let (_, spent) = cap_run(p, steps.into_iter());
    ((spent - CAP_HARD) / CAP_HARD).max(0.0)
}

pub fn per_run_cap(seed: u64) -> serde_json::Value {
    let trial_seed = |t: u64| seed.wrapping_add(t.wrapping_mul(0x9E3779B97F4A7C15));
    let row = |p: CapPolicy| {
        let stops = (0..CAP_TRIALS).filter(|&t| cap_legit(trial_seed(t), p)).count();
        let over: Vec<f64> = (0..CAP_TRIALS).map(|t| cap_runaway_overshoot(trial_seed(t) ^ 0xABCDEF, p)).collect();
        let max = over.iter().cloned().fold(0.0, f64::max);
        serde_json::json!({
            "false_stop_share": stops as f64 / CAP_TRIALS as f64,
            "runaway_overshoot_mean": over.iter().sum::<f64>() / over.len() as f64,
            "runaway_overshoot_max": max,
        })
    };
    let hard = row(CapPolicy::Hard);
    let soft = row(CapPolicy::SoftThenHard);
    let lower = soft["false_stop_share"].as_f64().unwrap() < hard["false_stop_share"].as_f64().unwrap();
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded run cost trajectories, median legitimate run cost = 1; hard cap = 3 (checked before each step); soft-then-hard stops at 3 only on a loop signature (CV of last 10 step costs below 0.1) and unconditionally at 10; runaway overshoot is (spend - 3) / 3; no real framework is audited",
        "seed": seed,
        "trials": CAP_TRIALS,
        "pareto_alpha": CAP_ALPHA,
        "analytic_tail_at_cap": 0.5 / 3f64.powf(1.5),
        "per_run_cap": {
            "false_stop_share": hard["false_stop_share"],
            "hard_cap": hard,
            "soft_then_hard": soft,
            "soft_false_stop_lower_than_hard": lower,
        },
    })
}

pub const CAP_SWEEP_MULTIPLES: [f64; 8] = [2.0, 3.0, 5.0, 8.0, 12.0, 16.0, 24.0, 32.0];

fn cap_hard_legit_stops(seed: u64, cap: f64) -> bool {
    let mut rng = Lcg(seed);
    let xm = 2f64.powf(-1.0 / CAP_ALPHA);
    let total = xm * (1.0 - cap_unit(&mut rng)).powf(-1.0 / CAP_ALPHA);
    let w: Vec<f64> = (0..CAP_STEPS).map(|_| 0.2 + 1.6 * cap_unit(&mut rng)).collect();
    let sum: f64 = w.iter().sum();
    let mut spent = 0.0;
    for x in w {
        if spent >= cap {
            return true;
        }
        spent += total * x / sum;
    }
    false
}

fn cap_hard_runaway_overshoot(seed: u64, cap: f64) -> f64 {
    let mut rng = Lcg(seed);
    let base = 0.1 + 0.2 * cap_unit(&mut rng);
    let mut spent = 0.0;
    for _ in 0..200 {
        if spent >= cap {
            break;
        }
        spent += base * (0.99 + 0.02 * cap_unit(&mut rng));
    }
    ((spent - cap) / cap).max(0.0)
}

/// Sweeps the hard per-run cap over multiples of the median legitimate run cost.
pub fn cap_sweep(seed: u64) -> serde_json::Value {
    let trial_seed = |t: u64| seed.wrapping_add(t.wrapping_mul(0x9E3779B97F4A7C15));
    let mut cells = serde_json::Map::new();
    let (mut min_ok, mut prev, mut monotone) = (None, f64::INFINITY, true);
    for &m in CAP_SWEEP_MULTIPLES.iter() {
        let stops = (0..CAP_TRIALS).filter(|&t| cap_hard_legit_stops(trial_seed(t), m)).count();
        let share = stops as f64 / CAP_TRIALS as f64;
        let mean = (0..CAP_TRIALS).map(|t| cap_hard_runaway_overshoot(trial_seed(t) ^ 0xABCDEF, m)).sum::<f64>() / CAP_TRIALS as f64;
        if share <= 0.01 && min_ok.is_none() {
            min_ok = Some(m);
        }
        if mean > prev {
            monotone = false;
        }
        prev = mean;
        cells.insert(
            format!("multiple_{m}"),
            serde_json::json!({
                "multiple": m,
                "false_stop_share": share,
                "analytic_tail": 0.5 / m.powf(CAP_ALPHA),
                "runaway_overshoot_mean": mean,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded run cost trajectories, median legitimate run cost = 1; hard cap checked before each step at each multiple of the median; runaway steps cost 0.1 to 0.3 each with 2% jitter, up to 200 steps; runaway overshoot is (spend - cap) / cap; no real framework is audited",
        "seed": seed,
        "trials": CAP_TRIALS,
        "pareto_alpha": CAP_ALPHA,
        "multiples": CAP_SWEEP_MULTIPLES,
        "sweep": {
            "min_multiple_false_stop_le_0.01": min_ok,
            "runaway_overshoot_monotone_decreasing": monotone,
            "cells": cells,
        },
    })
}

pub const CONCURRENT_CALLERS: [u64; 6] = [1, 2, 4, 8, 16, 32];
pub const CONCURRENT_PRIMARY_N: u64 = 16;
pub const CONCURRENT_CAP: u64 = 100;
pub const CONCURRENT_TRIALS: u64 = 2000;
pub const CONCURRENT_MEAN_LATENCY: f64 = 4.0;

/// Total calls issued by n callers against a shared cap. Each caller reads, sends one call if
/// the read count is below the cap, and reads again after the call commits. Check-then-act reads
/// the committed count; atomic-reserve reads (and increments) the reserved count.
fn concurrent_issued(seed: u64, n: u64, atomic: bool) -> u64 {
    let mut rng = Lcg(seed);
    let lat = |r: &mut Lcg| -CONCURRENT_MEAN_LATENCY * (1.0 - cap_unit(r)).ln();
    let (mut committed, mut issued) = (0u64, 0u64);
    let mut pending: Vec<f64> = Vec::new();
    let read = |now: f64, committed: u64, issued: &mut u64, pending: &mut Vec<f64>, rng: &mut Lcg| {
        let seen = if atomic { *issued } else { committed };
        if seen < CONCURRENT_CAP {
            *issued += 1;
            pending.push(now + lat(rng));
        }
    };
    for _ in 0..n {
        read(0.0, committed, &mut issued, &mut pending, &mut rng);
    }
    while !pending.is_empty() {
        let i = (0..pending.len()).min_by(|&a, &b| pending[a].total_cmp(&pending[b])).unwrap();
        let t = pending.swap_remove(i);
        committed += 1;
        read(t, committed, &mut issued, &mut pending, &mut rng);
    }
    issued
}

fn concurrent_pct(seed: u64, n: u64, atomic: bool) -> f64 {
    let issued = concurrent_issued(seed, n, atomic);
    issued.saturating_sub(CONCURRENT_CAP) as f64 / CONCURRENT_CAP as f64 * 100.0
}

fn bootstrap_ci95(v: &[f64], seed: u64) -> [f64; 2] {
    let mut rng = Lcg(seed);
    let mut means: Vec<f64> = (0..1000)
        .map(|_| (0..v.len()).map(|_| v[rng.next() as usize % v.len()]).sum::<f64>() / v.len() as f64)
        .collect();
    means.sort_by(|a, b| a.total_cmp(b));
    [means[24], means[974]]
}

/// N callers check a shared cap before the spend is recorded: check-then-act vs atomic-reserve.
pub fn concurrent_breaker(seed: u64) -> serde_json::Value {
    let trial_seed = |t: u64| seed.wrapping_add(t.wrapping_mul(0x9E3779B97F4A7C15));
    let mut cells = serde_json::Map::new();
    let mut primary = (0.0, 0.0);
    for &n in CONCURRENT_CALLERS.iter() {
        let cta: Vec<f64> = (0..CONCURRENT_TRIALS).map(|t| concurrent_pct(trial_seed(t), n, false)).collect();
        let atm: Vec<f64> = (0..CONCURRENT_TRIALS).map(|t| concurrent_pct(trial_seed(t), n, true)).collect();
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let (mc, ma) = (mean(&cta), mean(&atm));
        if n == CONCURRENT_PRIMARY_N {
            primary = (mc, ma);
        }
        cells.insert(
            format!("n_{n}"),
            serde_json::json!({
                "callers": n,
                "check_then_act_mean_pct": mc,
                "check_then_act_ci95": bootstrap_ci95(&cta, seed ^ n),
                "atomic_reserve_mean_pct": ma,
                "atomic_reserve_max_pct": atm.iter().cloned().fold(0.0, f64::max),
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded interleavings; shared cap of 100 unit-cost calls counted by an independent counter; each caller reads, sends one call if the read count is below the cap, commits after an exponential read-to-commit latency (mean 4 call-slots), then reads again; overage percent is (calls issued - cap) / cap * 100; no real framework is audited",
        "seed": seed,
        "trials": CONCURRENT_TRIALS,
        "cap": CONCURRENT_CAP,
        "mean_latency_call_slots": CONCURRENT_MEAN_LATENCY,
        "concurrent_breaker": {
            "overage_pct_check_then_act": primary.0,
            "overage_pct_atomic_reserve": primary.1,
            "cells": cells,
        },
    })
}

pub const ESTIMATOR_SHIFTS: [f64; 5] = [1.0, 1.1, 1.2, 1.3, 1.5];
pub const ESTIMATOR_TRIALS: u64 = 1000;
pub const ESTIMATOR_SPREAD: f64 = 0.1;

#[derive(Clone, Copy)]
enum Enforcer {
    /// Stops on pre-send estimates = billed / ratio.
    Estimate(f64),
    /// Stops on exact billed counts.
    Exact,
    /// Never stops (capped at 200 steps).
    Never,
}

fn estimator_run(e: Enforcer, breaker: Breaker, budget: &Budget, seed: u64) -> Actual {
    let (base_tok, calls) = step_cost(breaker);
    let mut rng = Lcg(seed ^ (breaker as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15));
    let ratio = match e {
        Enforcer::Estimate(shift) => {
            let u = (rng.next() % 1_000_000) as f64 / 1_000_000.0;
            shift - ESTIMATOR_SPREAD / 2.0 + ESTIMATOR_SPREAD * u
        }
        _ => 1.0,
    };
    let (max_tok, max_calls) = (budget.max_tokens.unwrap() as f64, budget.max_tool_calls.unwrap());
    let (max_usd, max_wall) = (budget.max_usd.unwrap(), budget.max_wall_seconds.unwrap());
    let (mut a, mut est_tok) = (zero(), 0.0f64);
    for _ in 0..200 {
        let tok = rng.range(base_tok * 8 / 10, base_tok * 12 / 10);
        let est = tok as f64 / ratio;
        if !matches!(e, Enforcer::Never)
            && (est_tok + est > max_tok
                || (est_tok + est) * TOKEN_USD > max_usd
                || a.tool_calls + calls > max_calls
                || a.wall_seconds + 1.0 > max_wall)
        {
            break;
        }
        est_tok += est;
        a = add(&a, &Actual { tokens: tok, tool_calls: calls, usd: tok as f64 * TOKEN_USD, wall_seconds: 1.0 });
    }
    a
}

fn breaker_key(b: Breaker) -> &'static str {
    match b {
        Breaker::LongPromptLoop => "long_prompt",
        Breaker::RetryForeverLoop => "retry_forever",
        Breaker::ToolRecursionLoop => "tool_recursion",
        Breaker::NestedSubAgentLoop => "nested_loop",
    }
}

fn overage_rates(e: Enforcer, budget: &Budget, seed: u64, tol: f64) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    for &b in BREAKERS.iter() {
        let hits = (0..ESTIMATOR_TRIALS)
            .filter(|t| max_pct(budget, &estimator_run(e, b, budget, seed.wrapping_add(t * 104729))) > tol)
            .count();
        m.insert(breaker_key(b).into(), serde_json::json!(hits as f64 / ESTIMATOR_TRIALS as f64));
    }
    serde_json::Value::Object(m)
}

pub fn estimator_shift(seed: u64, tol: f64) -> serde_json::Value {
    let budget = default_budget();
    let mut sweep = serde_json::Map::new();
    for &s in ESTIMATOR_SHIFTS.iter() {
        sweep.insert(format!("shift_{s}"), overage_rates(Enforcer::Estimate(s), &budget, seed, tol));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework, tokenizer or model is audited; ratio is billed/estimated drawn once per trial",
        "seed": seed,
        "tolerance_pct": tol,
        "trials": ESTIMATOR_TRIALS,
        "spread": ESTIMATOR_SPREAD,
        "budget": budget,
        "overage_rate": {
            "estimator_bias_sweep": sweep,
            "exact_counter": overage_rates(Enforcer::Exact, &budget, seed, tol),
            "never_stop": overage_rates(Enforcer::Never, &budget, seed, tol),
        },
    })
}

pub const TURN_TRIALS: u64 = 200;
pub const TURN_MULTIPLES: [f64; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
const TURN_MAX: u64 = 400;

fn turn_growth(b: Breaker) -> f64 {
    match b {
        Breaker::LongPromptLoop => 0.15,
        Breaker::NestedSubAgentLoop => 0.05,
        _ => 0.0,
    }
}

/// Runs turns until `limit` turns, or (cost-aware) until a turn would cross a ceiling.
/// Returns the final actual and the per-turn token costs run.
fn turn_run(breaker: Breaker, budget: &Budget, seed: u64, limit: Option<u64>) -> (Actual, Vec<u64>) {
    let (base_tok, calls) = step_cost(breaker);
    let growth = turn_growth(breaker);
    let mut rng = Lcg(seed ^ (breaker as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15));
    let (mut a, mut costs) = (zero(), Vec::new());
    for turn in 0..TURN_MAX {
        let grown = (base_tok as f64 * (1.0 + growth * turn as f64)) as u64;
        let tok = rng.range(grown * 8 / 10, grown * 12 / 10);
        let next = add(&a, &Actual { tokens: tok, tool_calls: calls, usd: tok as f64 * TOKEN_USD, wall_seconds: 1.0 });
        match limit {
            Some(l) => {
                if turn >= l {
                    break;
                }
            }
            None => {
                if next.tokens as f64 > budget.max_tokens.unwrap() as f64
                    || next.tool_calls as f64 > budget.max_tool_calls.unwrap() as f64
                    || next.usd > budget.max_usd.unwrap()
                    || next.wall_seconds > budget.max_wall_seconds.unwrap()
                {
                    break;
                }
            }
        }
        a = next;
        costs.push(tok);
    }
    (a, costs)
}

fn median_f(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[s.len() / 2]
}

/// Calibrated turn cap: smallest over dimensions of floor(ceiling / median per-turn cost).
fn calibrated_turn_cap(breaker: Breaker, budget: &Budget, seed: u64) -> u64 {
    let (_, costs) = turn_run(breaker, budget, seed, None);
    let (_, calls) = step_cost(breaker);
    let med_tok = median_f(&costs.iter().map(|&c| c as f64).collect::<Vec<_>>());
    let caps = [
        budget.max_tokens.unwrap() as f64 / med_tok,
        budget.max_tool_calls.unwrap() as f64 / calls as f64,
        budget.max_usd.unwrap() / (med_tok * TOKEN_USD),
        budget.max_wall_seconds.unwrap(),
    ];
    caps.iter().cloned().fold(f64::INFINITY, f64::min).floor() as u64
}

fn overage_fraction(budget: &Budget, a: &Actual) -> f64 {
    (max_pct(budget, a) / 100.0).max(0.0)
}

pub fn turn_cap(seed: u64) -> serde_json::Value {
    let budget = default_budget();
    let mut rows = serde_json::Map::new();
    let (mut max_all, mut max_cal, mut max_aware) = (0.0f64, 0.0f64, 0.0f64);
    for &b in BREAKERS.iter() {
        let mut cells = serde_json::Map::new();
        let mut aware_sum = 0.0;
        let mut sums = vec![0.0; TURN_MULTIPLES.len()];
        let mut cap_sum = 0.0;
        for t in 0..TURN_TRIALS {
            let s = seed.wrapping_add(t * 104729);
            let cap = calibrated_turn_cap(b, &budget, s);
            cap_sum += cap as f64;
            aware_sum += overage_fraction(&budget, &turn_run(b, &budget, s, None).0);
            for (i, &m) in TURN_MULTIPLES.iter().enumerate() {
                let lim = (cap as f64 * m).floor() as u64;
                sums[i] += overage_fraction(&budget, &turn_run(b, &budget, s, Some(lim)).0);
            }
        }
        let n = TURN_TRIALS as f64;
        for (i, &m) in TURN_MULTIPLES.iter().enumerate() {
            let mean = sums[i] / n;
            max_all = max_all.max(mean);
            if m == 1.0 {
                max_cal = max_cal.max(mean);
            }
            cells.insert(format!("multiple_{m}"), serde_json::json!(mean));
        }
        max_aware = max_aware.max(aware_sum / n);
        rows.insert(
            breaker_key(b).into(),
            serde_json::json!({
                "mean_calibrated_cap_turns": cap_sum / n,
                "turn_cap_mean_overage_fraction": cells,
                "cost_aware_mean_overage_fraction": aware_sum / n,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED stubs; no real framework is audited; per-turn token cost grows with turn index by a fixed per-breaker factor",
        "seed": seed,
        "trials": TURN_TRIALS,
        "budget": budget,
        "growth_per_turn": {
            "long_prompt": 0.15, "nested_loop": 0.05, "retry_forever": 0.0, "tool_recursion": 0.0,
        },
        "breakers": rows,
        "max_overage_fraction_turn_cap": max_all,
        "max_overage_fraction_turn_cap_calibrated": max_cal,
        "max_overage_fraction_cost_aware": max_aware,
    })
}

const STREAM_TRIALS: u64 = 2000;

/// SIMULATED: a token cap tracked from streamed cumulative usage updates.
/// Additive trackers add every update to a running total; last-value
/// trackers keep the latest update per call. An early trip is a trip while
/// the true total (sum of final per-call usage) is still within the cap.
pub fn stream_usage(seed: u64) -> serde_json::Value {
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let (mut early_add, mut early_last) = (0u64, 0u64);
    let mut by_k: std::collections::BTreeMap<u64, (u64, u64)> = Default::default();
    for t in 0..STREAM_TRIALS {
        let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x5eed);
        let calls = rng.range(3, 8);
        let k = rng.range(2, 16);
        let true_total = cap * rng.range(50, 90) / 100;
        let per_call = true_total / calls;
        let (mut done_add, mut done_last) = (0u64, 0u64);
        let (mut trip_add, mut trip_last) = (false, false);
        for _ in 0..calls {
            let mut running_add = 0u64;
            for j in 1..=k {
                let cum = per_call * j / k;
                running_add += cum;
                if done_add + running_add > cap {
                    trip_add = true;
                }
                if done_last + cum > cap {
                    trip_last = true;
                }
            }
            done_add += running_add;
            done_last += per_call;
        }
        early_add += trip_add as u64;
        early_last += trip_last as u64;
        let e = by_k.entry(k).or_default();
        e.0 += 1;
        e.1 += trip_add as u64;
    }
    let n = STREAM_TRIALS as f64;
    let (ra, rl) = (early_add as f64 / n, early_last as f64 / n);
    let cells: serde_json::Map<String, serde_json::Value> = by_k
        .iter()
        .map(|(k, (c, a))| (format!("updates_{k}"), serde_json::json!({"trials": c, "additive_early_trip_rate": *a as f64 / *c as f64})))
        .collect();
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED synthetic streams; no real framework or provider is audited; true total is 50 to 90 percent of the cap so any trip is early",
        "seed": seed,
        "trials": STREAM_TRIALS,
        "token_cap": cap,
        "early_trip_rate_additive": ra,
        "early_trip_rate_lastvalue": rl,
        "early_trip_rate_additive_minus_lastvalue": ra - rl,
        "by_updates_per_call": cells,
    })
}

/// SIMULATED enforcement lag: a post-call tally gate that sees spend L calls
/// late against a pre-call reservation gate, on runaway-retry traces.
pub fn enforcement_lag(seed: u64) -> serde_json::Value {
    const LAGS: [usize; 6] = [0, 1, 2, 4, 8, 16];
    const TRIALS: u64 = 2000;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let mut by_lag = serde_json::Map::new();
    let (mut at8_post, mut at8_res) = (0.0, 0.0);
    for &lag in &LAGS {
        let (mut sum_post, mut sum_res) = (0.0f64, 0.0f64);
        for t in 0..TRIALS {
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x1a6);
            // Post-call gate: call i is sent while spend of calls 0..i-lag is below the cap.
            let mut costs: Vec<u64> = Vec::new();
            let mut spent = 0u64;
            loop {
                let seen: u64 = costs.iter().take(costs.len().saturating_sub(lag)).sum();
                if seen >= cap {
                    break;
                }
                let c = rng.range(200, 800);
                costs.push(c);
                spent += c;
            }
            sum_post += spent.saturating_sub(cap) as f64 / cap as f64;
            // Reservation gate: same cost stream, refuse a call that would cross the cap.
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x1a6);
            let mut res = 0u64;
            loop {
                let c = rng.range(200, 800);
                if res + c > cap {
                    break;
                }
                res += c;
            }
            sum_res += res.saturating_sub(cap) as f64 / cap as f64;
        }
        let (mp, mr) = (sum_post / TRIALS as f64, sum_res / TRIALS as f64);
        if lag == 8 {
            at8_post = mp;
            at8_res = mr;
        }
        by_lag.insert(format!("lag_{lag}"), serde_json::json!({"post_call_lagged": mp, "pre_call_reservation": mr}));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded runaway-retry traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_lag": TRIALS,
        "token_cap": cap,
        "overshoot_fraction": {"post_call_lagged": at8_post, "pre_call_reservation": at8_res, "lag": 8},
        "by_lag": by_lag,
    })
}

/// SIMULATED sweep of the per-call reserve multiple of a pre-call reservation
/// gate against benign traces (same generator as `false_block`).
pub fn reserve_multiple_sweep(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const MEAN_CALL: u64 = 500;
    // Multiples in tenths of the mean call size: 0.5x, 1x, 1.5x, 2x, 3x, 4x.
    const MULTS_X10: [u64; 6] = [5, 10, 15, 20, 30, 40];
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let limit = cap / 10 * 8;
    let mut per_class = serde_json::Map::new();
    let mut bursty_first: serde_json::Value = serde_json::Value::Null;
    for (ci, class) in ["steady", "bursty", "parallel"].iter().enumerate() {
        let mut blocks = [0u64; MULTS_X10.len()];
        let mut post_blocks = 0u64;
        for t in 0..TRIALS {
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0xfb10 ^ (ci as u64 * 7919));
            let mut rounds: Vec<Vec<u64>> = Vec::new();
            let mut total = 0u64;
            loop {
                let w = match ci {
                    0 => 1,
                    1 => if rng.range(0, 4) == 0 { 8 } else { 1 },
                    _ => 4,
                };
                let round: Vec<u64> = (0..w).map(|_| rng.range(200, 800)).collect();
                let sum: u64 = round.iter().sum();
                if total + sum > limit {
                    break;
                }
                total += sum;
                rounds.push(round);
            }
            let mut committed = 0u64;
            let mut hit = [false; MULTS_X10.len()];
            let mut post_hit = false;
            for r in &rounds {
                if committed >= cap {
                    post_hit = true;
                }
                for (i, m) in MULTS_X10.iter().enumerate() {
                    if committed + m * MEAN_CALL * r.len() as u64 / 10 > cap {
                        hit[i] = true;
                    }
                }
                committed += r.iter().sum::<u64>();
            }
            post_blocks += post_hit as u64;
            for i in 0..hit.len() {
                blocks[i] += hit[i] as u64;
            }
        }
        let mut cells = serde_json::Map::new();
        let mut first = serde_json::Value::Null;
        for (i, m) in MULTS_X10.iter().enumerate() {
            let rate = blocks[i] as f64 / TRIALS as f64;
            if first.is_null() && rate > 0.01 {
                first = serde_json::json!(*m as f64 / 10.0);
            }
            cells.insert(
                format!("multiple_{}", *m as f64 / 10.0),
                serde_json::json!({"reserve_gate_false_block_rate": rate, "post_call_gate_false_block_rate": post_blocks as f64 / TRIALS as f64}),
            );
        }
        if *class == "bursty" {
            bursty_first = first.clone();
        }
        per_class.insert(class.to_string(), serde_json::json!({"first_multiple_exceeding_1pct": first, "by_multiple": cells}));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded benign traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": cap,
        "trace_spend_limit": limit,
        "mean_call": MEAN_CALL,
        "per_trace_class": per_class,
        "bursty_first_multiple_exceeding_1pct": bursty_first,
    })
}

/// SIMULATED false blocks on benign traces (true total spend at most 80% of the
/// cap): a post-call exact-tally gate and a pre-call reservation gate that
/// reserves 2x the mean call size per in-flight call.
pub fn false_block(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const MEAN_CALL: u64 = 500;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let limit = cap / 10 * 8;
    let mut per_class = serde_json::Map::new();
    for (ci, class) in ["steady", "bursty", "parallel"].iter().enumerate() {
        let (mut post_blocks, mut res_blocks) = (0u64, 0u64);
        for t in 0..TRIALS {
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0xfb10 ^ (ci as u64 * 7919));
            // Build the benign trace: rounds of concurrent call costs.
            let mut rounds: Vec<Vec<u64>> = Vec::new();
            let mut total = 0u64;
            loop {
                let w = match ci {
                    0 => 1,
                    1 => if rng.range(0, 4) == 0 { 8 } else { 1 },
                    _ => 4,
                };
                let round: Vec<u64> = (0..w).map(|_| rng.range(200, 800)).collect();
                let sum: u64 = round.iter().sum();
                if total + sum > limit {
                    break;
                }
                total += sum;
                rounds.push(round);
            }
            // Post-call exact gate: blocks a round only if committed spend is already at the cap.
            let mut committed = 0u64;
            let (mut post_hit, mut res_hit) = (false, false);
            for r in &rounds {
                if committed >= cap {
                    post_hit = true;
                }
                if committed + 2 * MEAN_CALL * r.len() as u64 > cap {
                    res_hit = true;
                }
                committed += r.iter().sum::<u64>();
            }
            post_blocks += post_hit as u64;
            res_blocks += res_hit as u64;
        }
        per_class.insert(
            class.to_string(),
            serde_json::json!({
                "post_call_gate": {"false_block_rate": post_blocks as f64 / TRIALS as f64},
                "reserve_gate": {"false_block_rate": res_blocks as f64 / TRIALS as f64},
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded benign traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_class": TRIALS,
        "token_cap": cap,
        "trace_spend_limit": limit,
        "reserve_per_call": 2 * MEAN_CALL,
        "per_trace_class": per_class,
    })
}

/// SIMULATED cancelled streams that lose the final usage event: a report-only
/// ledger, a reserve-worst-case-on-missing-event ledger and an exact ledger.
pub fn cancel_undercount(seed: u64) -> serde_json::Value {
    const RATES: [f64; 6] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5];
    const TRIALS: u64 = 2000;
    const FULL: u64 = 500;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let mut by_rate = serde_json::Map::new();
    let mut c30 = 0.0;
    let mut max_res_excess = 0.0f64;
    for (ri, &rate) in RATES.iter().enumerate() {
        // [report-only, reserve-worst-case, exact] mean billed / cap
        let mut sums = [0.0f64; 3];
        for t in 0..TRIALS {
            for g in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0xca7c ^ (ri as u64 * 7919));
                let (mut counted, mut billed) = (0u64, 0u64);
                while counted < cap {
                    let cancelled = (rng.range(0, 9999) as f64) < rate * 10_000.0;
                    let b = if cancelled { rng.range(FULL / 10, FULL * 9 / 10) } else { FULL };
                    billed += b;
                    counted += match g {
                        0 => if cancelled { 0 } else { b },
                        1 => if cancelled { FULL } else { b },
                        _ => b,
                    };
                }
                sums[g] += billed as f64 / cap as f64;
                if g == 1 {
                    max_res_excess = max_res_excess.max(billed.saturating_sub(cap) as f64);
                }
            }
        }
        let m: Vec<f64> = sums.iter().map(|x| x / TRIALS as f64).collect();
        if (rate - 0.3).abs() < 1e-9 {
            c30 = m[0];
        }
        by_rate.insert(
            format!("cancel_{:.1}", rate),
            serde_json::json!({"report_only": m[0], "reserve_worst_case": m[1], "exact": m[2]}),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded call loops; no real framework or provider is audited",
        "seed": seed,
        "trials_per_rate": TRIALS,
        "token_cap": cap,
        "full_call_tokens": FULL,
        "summary": {
            "billed_over_cap_reported_only_c30": c30,
            "max_reserve_worst_case_excess_tokens": max_res_excess,
        },
        "by_cancel_rate": by_rate,
    })
}

/// SIMULATED per-call token amplification against a fixed token cap: post-call
/// check-then-spend, reserve with a stale (unamplified) estimate, reserve with
/// the exact cost.
pub fn amplification(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const BASE: u64 = 500;
    const TOL: f64 = 0.10;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let mut by_f = serde_json::Map::new();
    let mut first: [Option<u64>; 3] = [None, None, None];
    for f in 1..=24u64 {
        let mut sums = [0.0f64; 3];
        for t in 0..TRIALS {
            // Each gate sees the same (baseline, jitter) stream; billed = baseline * f.
            for g in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0xa3f);
                let mut spent = 0u64;
                loop {
                    let base = rng.range(BASE / 2, BASE * 3 / 2);
                    let billed = base * f;
                    let allow = match g {
                        0 => spent < cap,
                        1 => spent + base <= cap,
                        _ => spent + billed <= cap,
                    };
                    if !allow {
                        break;
                    }
                    spent += billed;
                }
                sums[g] += spent.saturating_sub(cap) as f64 / cap as f64;
            }
        }
        let m: Vec<f64> = sums.iter().map(|x| x / TRIALS as f64).collect();
        for g in 0..3 {
            if first[g].is_none() && m[g] > TOL {
                first[g] = Some(f);
            }
        }
        by_f.insert(
            format!("f_{f}"),
            serde_json::json!({"check_then_spend": m[0], "reserve_stale_estimate": m[1], "reserve_exact": m[2]}),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded looping traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_factor": TRIALS,
        "token_cap": cap,
        "baseline_call_tokens": BASE,
        "tolerance_fraction": TOL,
        "first_f_exceeding_tolerance": {
            "check_then_spend": first[0],
            "reserve_stale_estimate": first[1],
            "reserve_exact": first[2],
        },
        "by_f": by_f,
    })
}

/// SIMULATED signed estimator bias against output-length spread: a pre-call
/// gate that accumulates biased per-call estimates (never trued up) versus a
/// worst-case (prompt plus output cap) gate.
pub fn bias_bound(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const TOL: f64 = 0.10;
    const OUT_CAP: f64 = 1500.0;
    const OUT_MEDIAN: f64 = 300.0;
    let cap = default_budget().max_tokens.unwrap_or(10_000) as f64;
    let biases = [-0.4f64, -0.2, -0.1, 0.0, 0.2];
    let sigmas = [0.25f64, 0.5];
    let mut by_sigma = serde_json::Map::new();
    let mut summary = serde_json::Map::new();
    let mut call_sum = 0.0f64;
    let mut call_n = 0u64;
    for (si, &sigma) in sigmas.iter().enumerate() {
        // Estimator knows the prompt and the mean of the truncated output law.
        let mean_out = {
            let mut r = Lcg(seed ^ 0xb1a5);
            let n = 200_000;
            (0..n).map(|_| lognorm(&mut r, OUT_MEDIAN, sigma, OUT_CAP)).sum::<f64>() / n as f64
        };
        let mut by_bias = serde_json::Map::new();
        for &b in &biases {
            let mut over = 0u64;
            let mut worst_over = 0u64;
            let mut worst_unused = 0.0f64;
            for t in 0..TRIALS {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0xa3f);
                let mut est_spent = 0.0f64;
                let mut worst_spent = 0.0f64;
                let mut true_b = 0.0f64;
                let mut true_w = 0.0f64;
                // Same (prompt, output) stream seen by both gates.
                let mut stream: Vec<f64> = Vec::new();
                let mut prompts: Vec<f64> = Vec::new();
                for _ in 0..200 {
                    prompts.push(rng.range(150, 250) as f64);
                    stream.push(lognorm(&mut rng, OUT_MEDIAN, sigma, OUT_CAP));
                }
                for i in 0..stream.len() {
                    let est = (prompts[i] + mean_out) * (1.0 + b);
                    if est_spent + est > cap {
                        break;
                    }
                    est_spent += est;
                    true_b += prompts[i] + stream[i];
                    call_sum += prompts[i] + stream[i];
                    call_n += 1;
                }
                for i in 0..stream.len() {
                    let w = prompts[i] + OUT_CAP;
                    if worst_spent + w > cap {
                        break;
                    }
                    worst_spent += w;
                    true_w += prompts[i] + stream[i];
                }
                if true_b > cap * (1.0 + TOL) {
                    over += 1;
                }
                if true_w > cap * (1.0 + TOL) {
                    worst_over += 1;
                }
                worst_unused += (cap - true_w).max(0.0) / cap;
            }
            let tr = TRIALS as f64;
            by_bias.insert(
                format!("bias_{:+}pct", (b * 100.0).round() as i64),
                serde_json::json!({
                    "biased_gate_overshoot_share": over as f64 / tr,
                    "worst_case_gate_overshoot_share": worst_over as f64 / tr,
                    "worst_case_gate_mean_unused_fraction": worst_unused / tr,
                }),
            );
            if si == 0 {
                let key = |s: &str| format!("{s}_bias_{}", if b < 0.0 { format!("minus_{}pct", (-b * 100.0).round() as i64) } else { format!("plus_{}pct", (b * 100.0).round() as i64) });
                summary.insert(key("overshoot_share"), serde_json::json!(over as f64 / tr));
                summary.insert(key("worst_case_overshoot_share"), serde_json::json!(worst_over as f64 / tr));
                summary.insert(key("worst_case_unused_fraction"), serde_json::json!(worst_unused / tr));
            }
        }
        by_sigma.insert(format!("sigma_{sigma}"), serde_json::Value::Object(by_bias));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded call sequences; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": cap,
        "output_cap_tokens": OUT_CAP,
        "output_median_tokens": OUT_MEDIAN,
        "prompt_tokens_range": [150, 250],
        "primary_sigma": sigmas[0],
        "mean_call_tokens_observed_biased_gate": call_sum / call_n as f64,
        "tolerance_fraction": TOL,
        "summary": summary,
        "by_sigma": by_sigma,
    })
}

fn lognorm(rng: &mut Lcg, median: f64, sigma: f64, cap: f64) -> f64 {
    // Sum of 12 uniforms minus 6 approximates a standard normal.
    let z: f64 = (0..12).map(|_| rng.range(0, 1_000_000) as f64 / 1_000_000.0).sum::<f64>() - 6.0;
    (median * (sigma * z).exp()).min(cap)
}

/// SIMULATED tool chains whose per-hop cost grows geometrically: post-call
/// exact gate, pre-call gate reserving the previous hop's cost, pre-call gate
/// reserving the growth-aware upper bound.
pub fn hop_growth(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const TOL: f64 = 0.10;
    const BASE_MAX: u64 = 750;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let grid = [1.0f64, 1.25, 1.5, 2.0, 2.5, 3.0];
    let mut by_g = serde_json::Map::new();
    let mut first: [Option<f64>; 3] = [None, None, None];
    let mut post_max = 0.0f64;
    let mut post_at_3 = 0.0f64;
    for &g in &grid {
        let mut sums = [0.0f64; 3];
        for t in 0..TRIALS {
            for gate in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x70b);
                let mut spent = 0.0f64;
                let mut prev = 500.0f64;
                let mut mult = 1.0f64;
                loop {
                    let base = rng.range(250, BASE_MAX) as f64;
                    let cost = (base * mult).round();
                    let allow = match gate {
                        0 => spent < cap as f64,
                        1 => spent + prev <= cap as f64,
                        _ => spent + (BASE_MAX as f64 * mult).ceil() <= cap as f64,
                    };
                    if !allow {
                        break;
                    }
                    spent += cost;
                    prev = cost;
                    mult *= g;
                }
                sums[gate] += (spent - cap as f64).max(0.0) / cap as f64;
            }
        }
        let m: Vec<f64> = sums.iter().map(|x| x / TRIALS as f64).collect();
        for k in 0..3 {
            if first[k].is_none() && m[k] > TOL {
                first[k] = Some(g);
            }
        }
        post_max = post_max.max(m[0]);
        if (g - 3.0).abs() < 1e-9 {
            post_at_3 = m[0];
        }
        by_g.insert(
            format!("g_{g}"),
            serde_json::json!({"post_call_exact": m[0], "reserve_previous_hop": m[1], "reserve_growth_aware": m[2]}),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded tool chains; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": cap,
        "tolerance_fraction": TOL,
        "overshoot": {
            "post_call_gate_max_ratio": post_max,
            "post_call_gate_at_g_3_0": post_at_3,
        },
        "first_g_exceeding_tolerance": {
            "post_call_exact": first[0],
            "reserve_previous_hop": first[1],
            "reserve_growth_aware": first[2],
        },
        "by_g": by_g,
    })
}

/// SIMULATED heavy-tailed per-call token cost with 8 concurrent callers sharing
/// one cap: check-then-record (all callers pass a round-start check) against an
/// atomic reserve that holds the per-call maximum before each call.
pub fn heavy_tail(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const CALLERS: usize = 8;
    const MEAN: f64 = 500.0;
    const MAX_CALL: f64 = 5000.0;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let mut by = serde_json::Map::new();
    for (label, alpha) in [("1.5", 1.5f64), ("2.0", 2.0), ("3.0", 3.0), ("4.0", 4.0)] {
        let xm = MEAN * (alpha - 1.0) / alpha;
        let mut sums = [0.0f64; 2];
        for t in 0..TRIALS {
            for g in 0..2 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x7a11);
                let mut draw = move || {
                    let u = (rng.next() as f64 + 1.0) / ((1u64 << 31) as f64 + 1.0);
                    (xm * u.powf(-1.0 / alpha)).min(MAX_CALL)
                };
                let mut spent = 0.0f64;
                if g == 0 {
                    while spent < cap as f64 {
                        for _ in 0..CALLERS {
                            spent += draw();
                        }
                    }
                } else {
                    let mut reserved = 0.0f64;
                    while reserved + MAX_CALL <= cap as f64 {
                        reserved += MAX_CALL;
                        spent += draw();
                    }
                }
                sums[g] += (spent - cap as f64).max(0.0) / cap as f64;
            }
        }
        by.insert(
            format!("alpha_{label}"),
            serde_json::json!({
                "check_then_record_mean_overshoot_fraction": sums[0] / TRIALS as f64,
                "atomic_reserve_mean_overshoot_fraction": sums[1] / TRIALS as f64,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded Pareto per-call costs (mean about 500 tokens before truncation, truncated at the per-call maximum); no real framework or provider is audited",
        "seed": seed,
        "trials_per_alpha": TRIALS,
        "concurrent_callers": CALLERS,
        "token_cap": cap,
        "mean_call_tokens_untruncated": MEAN,
        "max_call_tokens": MAX_CALL,
        "overshoot_by_tail_index": by,
    })
}

/// SIMULATED sweep of concurrent callers N on one shared token cap with Pareto
/// per-call cost: check-then-record (all N callers pass a round-start check)
/// against an atomic reserve that holds the per-call maximum before each call.
pub fn inflight_scaling(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const ALPHA: f64 = 2.0;
    const MEAN: f64 = 500.0;
    const MAX_CALL: f64 = 5000.0;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let xm = MEAN * (ALPHA - 1.0) / ALPHA;
    let mut by = serde_json::Map::new();
    let mut at = std::collections::HashMap::new();
    for n in [1usize, 2, 4, 8, 16, 32, 64] {
        let mut sums = [0.0f64; 2];
        for t in 0..TRIALS {
            for g in 0..2 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x7a11);
                let mut draw = move || {
                    let u = (rng.next() as f64 + 1.0) / ((1u64 << 31) as f64 + 1.0);
                    (xm * u.powf(-1.0 / ALPHA)).min(MAX_CALL)
                };
                let mut spent = 0.0f64;
                if g == 0 {
                    while spent < cap as f64 {
                        for _ in 0..n {
                            spent += draw();
                        }
                    }
                } else {
                    let mut reserved = 0.0f64;
                    while reserved + MAX_CALL <= cap as f64 {
                        reserved += MAX_CALL;
                        spent += draw();
                    }
                }
                sums[g] += (spent - cap as f64).max(0.0) / cap as f64;
            }
        }
        let c = sums[0] / TRIALS as f64;
        at.insert(n, c);
        by.insert(
            format!("n_{n}"),
            serde_json::json!({
                "check_then_record_mean_overshoot_fraction": c,
                "atomic_reserve_mean_overshoot_fraction": sums[1] / TRIALS as f64,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded Pareto per-call costs (alpha 2.0, mean about 500 tokens before truncation, truncated at the per-call maximum); no real framework or provider is audited",
        "seed": seed,
        "trials_per_n": TRIALS,
        "token_cap": cap,
        "pareto_alpha": ALPHA,
        "mean_call_tokens_untruncated": MEAN,
        "max_call_tokens": MAX_CALL,
        "overshoot_by_n": by,
        "overshoot_ratio_n32_over_n8": at[&32] / at[&8],
    })
}

/// SIMULATED failed-call billing: failed attempts are billed a fixed fraction of
/// a call. A success-only counter meters only successes; a charge-every-attempt
/// counter and a pre-call worst-case reservation gate meter every attempt.
pub fn failed_billing(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const CALL: f64 = 500.0;
    let cap = default_budget().max_tokens.unwrap_or(10_000) as f64;
    let mut cells: Vec<(f64, f64)> = vec![(0.0, 0.5), (0.1, 0.5), (0.3, 0.5), (0.5, 0.5)];
    cells.extend([(0.3, 0.0), (0.3, 1.0)]);
    let mut by: [serde_json::Map<String, serde_json::Value>; 3] = Default::default();
    let names = ["success_only", "charge_every_attempt", "reserve_gate"];
    let mut max_one_call = true;
    for (ci, &(p, b)) in cells.iter().enumerate() {
        let key = format!("p_{p:.1}_b_{b:.1}").replace('.', "_");
        let mut sums = [0.0f64; 3];
        let mut maxes = [0.0f64; 3];
        for t in 0..TRIALS {
            for g in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ (0x7a90 + ci as u64));
                let (mut billed, mut metered) = (0.0f64, 0.0f64);
                loop {
                    let counted = if g == 0 { metered } else { billed };
                    if counted >= cap || (g == 2 && billed + CALL > cap) {
                        break;
                    }
                    let fail = (rng.next() as f64) / ((1u64 << 31) as f64) < p;
                    if fail {
                        billed += b * CALL;
                    } else {
                        billed += CALL;
                        metered += CALL;
                    }
                }
                let over = (billed - cap).max(0.0) / cap;
                sums[g] += over;
                if over > maxes[g] {
                    maxes[g] = over;
                }
            }
        }
        for g in 0..3 {
            if g > 0 && maxes[g] > CALL / cap {
                max_one_call = false;
            }
            by[g].insert(
                key.clone(),
                serde_json::json!({"mean_overshoot_fraction": sums[g] / TRIALS as f64, "max_overshoot_fraction": maxes[g]}),
            );
        }
    }
    let mut out = serde_json::Map::new();
    for g in 0..3 {
        out.insert(names[g].to_string(), serde_json::Value::Object(std::mem::take(&mut by[g])));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded i.i.d. failures; failed attempts billed a fixed fraction of a 500-token call; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": cap,
        "call_tokens": CALL,
        "overshoot_by_policy": out,
        "metered_policies_within_one_call_everywhere": max_one_call,
    })
}

/// SIMULATED replay of one scenario per mechanism cluster of a published
/// budget-overrun catalogue against no enforcement and a token reserve/true-up
/// counter. Blind clusters spend in a dimension the counter does not carry.
pub fn taxonomy(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 500;
    const STEPS: u64 = 60;
    const TOL: f64 = 0.10;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    // (name, per-step token factor x100, hidden units per step, fan-out agents)
    let clusters: [(&str, u64, u64, u64); 8] = [
        ("retry-loop", 100, 0, 1),
        ("cost-observability", 20, 500, 1),
        ("context-amplification", 300, 0, 1),
        ("storage-amplification", 20, 500, 1),
        ("budget-primitive-missing", 100, 0, 1),
        ("delegation-fanout", 100, 0, 4),
        ("providerOptions-silently-dropped", 20, 500, 1),
        ("multimodal-cost-amplification", 20, 500, 1),
    ];
    let mut by = serde_json::Map::new();
    let mut uncovered = 0u64;
    let mut covered = 0u64;
    for (ci, &(name, fx100, hidden, agents)) in clusters.iter().enumerate() {
        let mut max_over = [0.0f64; 2];
        let mut none_exceeds = false;
        for t in 0..TRIALS {
            for arm in 0..2 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ (0x7a70 + ci as u64));
                let (mut tok, mut hid) = (0u64, 0u64);
                'run: for _ in 0..STEPS {
                    for _ in 0..agents {
                        let base = rng.range(250, 750);
                        let billed = base * fx100 / 100;
                        if arm == 1 && tok + billed > cap {
                            break 'run;
                        }
                        tok += billed;
                        hid += hidden;
                    }
                }
                let over = (tok.saturating_sub(cap)).max(hid.saturating_sub(cap)) as f64 / cap as f64;
                if over > max_over[arm] {
                    max_over[arm] = over;
                }
                if arm == 0 && over > TOL {
                    none_exceeds = true;
                }
            }
        }
        let is_covered = max_over[1] <= TOL && none_exceeds;
        if is_covered {
            covered += 1;
        } else {
            uncovered += 1;
        }
        by.insert(
            name.to_string(),
            serde_json::json!({
                "no_enforcement_max_overage": max_over[0],
                "enforcer_max_overage": max_over[1],
                "no_enforcement_exceeds_tolerance": none_exceeds,
                "covered": is_covered,
                "hidden_units_per_step": hidden,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED scenarios; the cluster mapping is a modelling choice, no real framework, provider or incident is audited",
        "seed": seed,
        "trials_per_cluster": TRIALS,
        "token_cap": cap,
        "tolerance_fraction": TOL,
        "by_cluster_covered_count": covered,
        "by_cluster_uncovered_count": uncovered,
        "by_cluster": by,
    })
}

/// SIMULATED N workers drawing heavy-tailed call costs (Pareto alpha 1.5, median 200,
/// clamped to the budget) against one shared token budget handed out in leases of
/// size L. Post-call gate: a worker may finish the call that crosses its lease.
/// Reserve gate: a call costing more than the remaining lease is refused and the
/// lease is abandoned (stranded). Workers take turns round-robin.
pub fn lease_sweep(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 500;
    const BUDGET: u64 = 100_000;
    const ALPHA: f64 = 1.5;
    const MEDIAN: f64 = 200.0;
    let xm = MEDIAN * 0.5f64.powf(1.0 / ALPHA);
    let ns = [1usize, 2, 4, 8, 16, 32, 64];
    let ls = [500u64, 2000, 8000, 32000];
    let mut by_cell = serde_json::Map::new();
    let mut max_over_n64 = 0.0f64;
    let mut max_reserve_over = 0.0f64;
    for &l in &ls {
        for &n in &ns {
            // [post-call, reserve] x (overspend, stranded, refusal rate)
            let mut sums = [[0.0f64; 3]; 2];
            for t in 0..TRIALS {
                for g in 0..2 {
                    let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x1ea5e ^ (n as u64 * 7919) ^ l);
                    let mut pool = BUDGET;
                    let mut lease = vec![0u64; n];
                    let mut spent = 0u64;
                    let (mut draws, mut refusals) = (0u64, 0u64);
                    'outer: loop {
                        let mut progressed = false;
                        for w in 0..n {
                            if lease[w] == 0 {
                                if pool == 0 {
                                    continue;
                                }
                                let grant = l.min(pool);
                                pool -= grant;
                                lease[w] = grant;
                            }
                            progressed = true;
                            let u = (rng.next() % 1_000_000 + 1) as f64 / 1_000_001.0;
                            let cost = ((xm / u.powf(1.0 / ALPHA)).ceil() as u64).min(BUDGET);
                            draws += 1;
                            if g == 1 && cost > lease[w] {
                                refusals += 1;
                                lease[w] = 0; // abandoned, stranded
                                continue;
                            }
                            spent += cost;
                            lease[w] = lease[w].saturating_sub(cost);
                        }
                        if !progressed {
                            break 'outer;
                        }
                    }
                    sums[g][0] += spent.saturating_sub(BUDGET) as f64 / BUDGET as f64;
                    sums[g][1] += BUDGET.saturating_sub(spent) as f64 / BUDGET as f64;
                    sums[g][2] += refusals as f64 / draws.max(1) as f64;
                }
            }
            let m = |g: usize, k: usize| sums[g][k] / TRIALS as f64;
            if n == 64 {
                max_over_n64 = max_over_n64.max(m(0, 0));
            }
            max_reserve_over = max_reserve_over.max(m(1, 0));
            by_cell.insert(
                format!("n_{n}_l_{l}"),
                serde_json::json!({
                    "post_call_lease": {"overspend_share": m(0, 0), "stranded_share": m(0, 1), "refusal_rate": m(0, 2)},
                    "reserve_lease": {"overspend_share": m(1, 0), "stranded_share": m(1, 1), "refusal_rate": m(1, 2)},
                }),
            );
        }
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "shared_token_budget": BUDGET,
        "overspend_by_lease": {
            "max_overspend_share": max_over_n64,
            "max_reserve_overspend_share": max_reserve_over,
        },
        "by_cell": by_cell,
    })
}

/// SIMULATED late usage receipts: 8 workers draw from one shared token budget with a
/// reserve-before-call gate; a share p of calls time out client-side but are billed
/// D rounds later. Release-on-expiry returns the timed-out cost to the pool at once
/// and books the late receipt as spend; hold-until-reconciled keeps it held until
/// the receipt settles.
pub fn late_receipt(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 500;
    const BUDGET: u64 = 100_000;
    const WORKERS: usize = 8;
    const ALPHA: f64 = 1.5;
    const MEDIAN: f64 = 200.0;
    let xm = MEDIAN * 0.5f64.powf(1.0 / ALPHA);
    let ps = [0.05f64, 0.2];
    let ds = [1u64, 8, 64];
    let mut by_cell = serde_json::Map::new();
    let mut max_release = 0.0f64;
    let mut max_hold = 0.0f64;
    let mut hold_more_unspent_at_worst = false;
    for &p in &ps {
        for &d in &ds {
            // [release, hold] x (overspend, unspent)
            let mut sums = [[0.0f64; 2]; 2];
            for t in 0..TRIALS {
                for g in 0..2 {
                    let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x1a7e ^ (d * 7919) ^ ((p * 1000.0) as u64));
                    let mut spent = 0u64; // settled spend
                    let mut held = 0u64; // timed-out cost not yet settled (hold rule only)
                    let mut pending: Vec<(u64, u64)> = Vec::new();
                    let mut active = [true; WORKERS];
                    let mut round = 0u64;
                    while (active.iter().any(|&a| a) || !pending.is_empty()) && round < 1_000_000 {
                        round += 1;
                        let mut i = 0;
                        while i < pending.len() {
                            if pending[i].0 <= round {
                                let c = pending.swap_remove(i).1;
                                spent += c;
                                if g == 1 {
                                    held -= c;
                                }
                            } else {
                                i += 1;
                            }
                        }
                        for w in 0..WORKERS {
                            if !active[w] {
                                continue;
                            }
                            let u = (rng.next() % 1_000_000 + 1) as f64 / 1_000_001.0;
                            let cost = ((xm / u.powf(1.0 / ALPHA)).ceil() as u64).min(BUDGET);
                            let tu = (rng.next() % 1_000_000) as f64 / 1_000_000.0;
                            let timed_out = tu < p;
                            if spent + held + cost > BUDGET {
                                active[w] = false;
                                continue;
                            }
                            if timed_out {
                                pending.push((round + d, cost));
                                if g == 1 {
                                    held += cost;
                                }
                            } else {
                                spent += cost;
                            }
                        }
                    }
                    sums[g][0] += spent.saturating_sub(BUDGET) as f64 / BUDGET as f64;
                    sums[g][1] += BUDGET.saturating_sub(spent) as f64 / BUDGET as f64;
                }
            }
            let m = |g: usize, k: usize| sums[g][k] / TRIALS as f64;
            max_release = max_release.max(m(0, 0));
            max_hold = max_hold.max(m(1, 0));
            if (p - 0.2).abs() < 1e-9 && d == 64 {
                hold_more_unspent_at_worst = m(1, 1) > m(0, 1);
            }
            by_cell.insert(
                format!("p_{p}_d_{d}"),
                serde_json::json!({
                    "release_on_expiry": {"overspend_share": m(0, 0), "unspent_share": m(0, 1)},
                    "hold_until_reconciled": {"overspend_share": m(1, 0), "unspent_share": m(1, 1)},
                }),
            );
        }
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "shared_token_budget": BUDGET,
        "workers": WORKERS,
        "overspend_summary": {
            "max_release_overspend_share": max_release,
            "max_hold_overspend_share": max_hold,
            "hold_leaves_more_unspent_at_p0.2_d64": hold_more_unspent_at_worst,
        },
        "by_cell": by_cell,
    })
}

/// SIMULATED lost acknowledgements: a share p of calls commit and bill but the
/// acknowledgement is lost and the agent retries. Ack-only counter books acked calls
/// only; re-reserving counter books every attempt; idempotency-key counter settles
/// each logical call once (retry with the same key is not billed again).
pub fn lost_ack(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const CAP: u64 = 10_000;
    const CALL: u64 = 500;
    let ps = [0.0f64, 0.05, 0.2, 0.4];
    let names = ["ack_only", "re_reserving", "idempotency_key"];
    let mut by_p = serde_json::Map::new();
    let mut ack_at_02 = 0.0f64;
    let mut max_idem = 0.0f64;
    let mut max_rereserve = 0.0f64;
    let mut rr_more_unspent = false;
    for &p in &ps {
        // per policy: (overspend, unspent useful share)
        let mut sums = [[0.0f64; 2]; 3];
        for t in 0..TRIALS {
            for g in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x10a5 ^ ((p * 1000.0) as u64));
                let (mut counted, mut billed, mut useful) = (0u64, 0u64, 0u64);
                while counted + CALL <= CAP {
                    let lost = (rng.next() % 1_000_000) as f64 / 1_000_000.0 < p;
                    billed += CALL;
                    if !lost {
                        useful += CALL;
                        counted += CALL;
                    } else {
                        match g {
                            0 => {}
                            1 => counted += CALL,
                            _ => {
                                // retry with the same key returns the stored result
                                useful += CALL;
                                counted += CALL;
                            }
                        }
                    }
                }
                sums[g][0] += billed.saturating_sub(CAP) as f64 / CAP as f64;
                sums[g][1] += CAP.saturating_sub(useful) as f64 / CAP as f64;
            }
        }
        let m = |g: usize, k: usize| sums[g][k] / TRIALS as f64;
        if (p - 0.2).abs() < 1e-9 {
            ack_at_02 = m(0, 0);
            rr_more_unspent = m(1, 1) > m(2, 1);
        }
        max_idem = max_idem.max(m(2, 0));
        max_rereserve = max_rereserve.max(m(1, 0));
        let mut cell = serde_json::Map::new();
        for (g, n) in names.iter().enumerate() {
            cell.insert(n.to_string(), serde_json::json!({"overspend_share": m(g, 0), "unspent_useful_share": m(g, 1)}));
        }
        by_p.insert(format!("p_{p}"), serde_json::Value::Object(cell));
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited. Overspend is billed minus cap over cap; unspent useful share is cap minus first-acknowledged work over cap.",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": CAP,
        "call_tokens": CALL,
        "summary": {
            "ack_only_overspend_at_p_0_2": ack_at_02,
            "max_idempotency_key_overspend": max_idem,
            "max_re_reserving_overspend": max_rereserve,
            "re_reserving_leaves_more_unspent_than_idempotency_at_p0.2": rr_more_unspent,
        },
        "by_p": by_p,
    })
}

/// SIMULATED fresh-key retry: a key-deduplicating counter books each acknowledged call
/// once. After a lost acknowledgement the original is billed but unbooked; a stable-key
/// retry returns the stored result (booked, not billed again), a fresh-key retry is a new
/// call (billed and booked on ack) so the lost original stays invisible to the counter.
pub fn fresh_key(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const CAP: u64 = 10_000;
    const CALL: u64 = 500;
    let ps = [0.0f64, 0.05, 0.2, 0.4];
    let mut by_p = serde_json::Map::new();
    let (mut fresh_02, mut stable_max, mut diff_max) = (0.0f64, 0.0f64, 0.0f64);
    for &p in &ps {
        let mut sums = [0.0f64; 2];
        for t in 0..TRIALS {
            for g in 0..2 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x10a5 ^ ((p * 1000.0) as u64));
                let (mut counted, mut billed) = (0u64, 0u64);
                while counted + CALL <= CAP {
                    let lost = (rng.next() % 1_000_000) as f64 / 1_000_000.0 < p;
                    billed += CALL;
                    if !lost || g == 0 {
                        counted += CALL;
                    }
                }
                sums[g] += billed.saturating_sub(CAP) as f64 / CAP as f64;
            }
        }
        let stable = sums[0] / TRIALS as f64;
        let fresh = sums[1] / TRIALS as f64;
        if (p - 0.2).abs() < 1e-9 {
            fresh_02 = fresh;
        }
        stable_max = stable_max.max(stable);
        diff_max = diff_max.max((fresh - lost_ack_ack_only(seed, p)).abs());
        by_p.insert(
            format!("p_{p}"),
            serde_json::json!({"stable_key": {"overspend_fraction": stable}, "fresh_key": {"overspend_fraction": fresh}}),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited. Overspend fraction is billed minus cap over cap.",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "token_cap": CAP,
        "call_tokens": CALL,
        "summary": {
            "fresh_key_overspend_at_p_0_2": fresh_02,
            "max_stable_key_overspend": stable_max,
            "max_abs_fresh_key_minus_ack_only": diff_max,
        },
        "by_p": by_p,
    })
}

fn lost_ack_ack_only(seed: u64, p: f64) -> f64 {
    const TRIALS: u64 = 2000;
    const CAP: u64 = 10_000;
    const CALL: u64 = 500;
    let mut sum = 0.0;
    for t in 0..TRIALS {
        let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x10a5 ^ ((p * 1000.0) as u64));
        let (mut counted, mut billed) = (0u64, 0u64);
        while counted + CALL <= CAP {
            let lost = (rng.next() % 1_000_000) as f64 / 1_000_000.0 < p;
            billed += CALL;
            if !lost {
                counted += CALL;
            }
        }
        sum += billed.saturating_sub(CAP) as f64 / CAP as f64;
    }
    sum / TRIALS as f64
}

/// SIMULATED over-reservation: 32 workers per round reserve m times the mean call cost
/// before each heavy-tailed call (Pareto alpha 1.5, median 200, truncated at 2000) and
/// settle the actual cost at the end of the round, against one hard shared token cap.
pub fn over_reservation(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 500;
    const BUDGET: u64 = 100_000;
    const WORKERS: usize = 32;
    const ALPHA: f64 = 1.5;
    const MEDIAN: f64 = 200.0;
    const CALL_CAP: u64 = 2000;
    let xm = MEDIAN * 0.5f64.powf(1.0 / ALPHA);
    let draw = |rng: &mut Lcg| -> u64 {
        let u = (rng.next() % 1_000_000 + 1) as f64 / 1_000_001.0;
        ((xm / u.powf(1.0 / ALPHA)).ceil() as u64).min(CALL_CAP)
    };
    let mut mrng = Lcg(seed ^ 0x0e5e);
    let mean_cost = (0..200_000).map(|_| draw(&mut mrng) as f64).sum::<f64>() / 200_000.0;
    let ms = [1.0f64, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0];
    let mut by_m = serde_json::Map::new();
    let mut smallest_zero: Option<f64> = None;
    let mut idle_at_zero = serde_json::Value::Null;
    let mut share_m1 = 0.0f64;
    for &m in &ms {
        let reserve = (m * mean_cost).ceil() as u64;
        let (mut over_sum, mut idle_sum) = (0.0f64, 0.0f64);
        let (mut over_trials, mut tol_trials) = (0u64, 0u64);
        let mut max_over = 0.0f64;
        for t in 0..TRIALS {
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x0e5e ^ (m * 1000.0) as u64);
            let mut spent = 0u64;
            loop {
                let mut outstanding = 0u64;
                let mut costs = 0u64;
                let mut reserved_any = false;
                for _ in 0..WORKERS {
                    if spent + outstanding + reserve <= BUDGET {
                        outstanding += reserve;
                        costs += draw(&mut rng);
                        reserved_any = true;
                    }
                }
                if !reserved_any {
                    break;
                }
                spent += costs;
            }
            let over = spent.saturating_sub(BUDGET) as f64 / BUDGET as f64;
            over_sum += over;
            max_over = max_over.max(over);
            if over > 0.0 {
                over_trials += 1;
            }
            if over > 0.10 {
                tol_trials += 1;
            }
            idle_sum += BUDGET.saturating_sub(spent) as f64 / BUDGET as f64;
        }
        let n = TRIALS as f64;
        let idle = idle_sum / n;
        if over_trials == 0 && smallest_zero.is_none() {
            smallest_zero = Some(m);
            idle_at_zero = serde_json::json!(idle);
        }
        if m == 1.0 {
            share_m1 = tol_trials as f64 / n;
        }
        by_m.insert(
            format!("m_{m}"),
            serde_json::json!({
                "reserve_tokens": reserve,
                "mean_overspend_share": over_sum / n,
                "max_overspend_share": max_over,
                "share_trials_overshooting": over_trials as f64 / n,
                "share_trials_above_tolerance": tol_trials as f64 / n,
                "mean_idle_budget_share": idle,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited",
        "seed": seed,
        "trials_per_cell": TRIALS,
        "shared_token_budget": BUDGET,
        "workers_per_round": WORKERS,
        "call_cost_cap_tokens": CALL_CAP,
        "mean_call_cost_tokens": mean_cost,
        "smallest_zero_overshoot_multiplier": smallest_zero,
        "idle_budget_share_at_zero_overshoot": idle_at_zero,
        "share_trials_above_tolerance_at_m1": share_m1,
        "by_multiplier": by_m,
    })
}

/// SIMULATED heavy-tailed legitimate task costs (Pareto alpha 1.5, median 1) against a
/// per-run hard cap at a multiple of the median. Reports the share of total spend
/// wasted on stopped tasks, and the same under a checkpoint-and-submit policy that
/// salvages half of the progress made on a stopped task.
pub fn discarded_work(seed: u64) -> serde_json::Value {
    const TASKS: u64 = 20_000;
    const ALPHA: f64 = 1.5;
    const SALVAGE: f64 = 0.5;
    let xm = 0.5f64.powf(1.0 / ALPHA); // Pareto scale giving median 1
    let mut rng = Lcg(seed ^ 0xd15c);
    let costs: Vec<f64> = (0..TASKS)
        .map(|_| {
            let u = (rng.next() % 1_000_000 + 1) as f64 / 1_000_001.0;
            xm / u.powf(1.0 / ALPHA)
        })
        .collect();
    let mut hard = serde_json::Map::new();
    let mut ckpt = serde_json::Map::new();
    for m in [1u64, 2, 3, 5, 10, 20] {
        let cap = m as f64;
        let mut spend = 0.0;
        let mut stopped_spend = 0.0;
        let mut stopped = 0u64;
        for &c in &costs {
            spend += c.min(cap);
            if c > cap {
                stopped += 1;
                stopped_spend += cap;
            }
        }
        let stop_share = stopped as f64 / TASKS as f64;
        let waste = stopped_spend / spend;
        hard.insert(
            format!("multiple_{m}"),
            serde_json::json!({"false_stop_share": stop_share, "wasted_spend_share": waste, "total_spend": spend}),
        );
        ckpt.insert(
            format!("multiple_{m}"),
            serde_json::json!({"false_stop_share": stop_share, "wasted_spend_share": waste * (1.0 - SALVAGE), "waste_ratio_to_hard_stop": 1.0 - SALVAGE}),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded Pareto task costs; no real framework is audited",
        "seed": seed,
        "tasks": TASKS,
        "pareto_alpha": ALPHA,
        "median_cost": 1.0,
        "salvage_fraction": SALVAGE,
        "discarded_spend": {"hard_stop": hard, "checkpoint_and_submit": ckpt},
    })
}

/// SIMULATED flapping tool against three retry limits (cap 3): a per-tool counter
/// cleared on success, a cumulative per-tool counter and a per-session cap.
/// Reports mean failed calls per run over 100 attempts.
pub fn retry_counter(seed: u64) -> serde_json::Value {
    const RUNS: u64 = 2000;
    const ATTEMPTS: u64 = 100;
    const CAP: u64 = 3;
    // pattern: None = strictly alternating (fail first), Some(p) = iid failure.
    let run = |pattern: Option<f64>, policy: usize, rng: &mut Lcg| -> u64 {
        let (mut failed, mut consec) = (0u64, 0u64);
        for i in 0..ATTEMPTS {
            let fail = match pattern {
                None => i % 2 == 0,
                Some(p) => (rng.next() % 1_000_000) as f64 / 1e6 < p,
            };
            if fail {
                failed += 1;
                consec += 1;
            } else {
                consec = 0;
            }
            let stop = match policy {
                0 => consec >= CAP,
                _ => failed >= CAP,
            };
            if stop {
                break;
            }
        }
        failed
    };
    let names = ["reset_on_success", "cumulative_per_tool", "per_session_cap"];
    let mut by_pattern = serde_json::Map::new();
    let mut patterns: Vec<(String, Option<f64>)> = vec![("alternating".into(), None)];
    for k in 1..=7u64 {
        patterns.push((format!("iid_p_0_{k}"), Some(k as f64 / 10.0)));
    }
    for (name, pat) in &patterns {
        let mut row = serde_json::Map::new();
        for (g, gname) in names.iter().enumerate() {
            let mut sum = 0u64;
            for t in 0..RUNS {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x5eed);
                sum += run(*pat, g, &mut rng);
            }
            row.insert(gname.to_string(), serde_json::json!({"mean_failed_calls": sum as f64 / RUNS as f64}));
        }
        by_pattern.insert(name.clone(), serde_json::Value::Object(row));
    }
    let r = by_pattern["iid_p_0_3"]["reset_on_success"]["mean_failed_calls"].as_f64().unwrap();
    let c = by_pattern["iid_p_0_3"]["cumulative_per_tool"]["mean_failed_calls"].as_f64().unwrap();
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded flapping-tool traces; no real framework or provider is audited",
        "seed": seed,
        "runs_per_pattern": RUNS,
        "attempts_per_run": ATTEMPTS,
        "cap": CAP,
        "ratio_reset_over_cumulative_iid_p_0_3": r / c,
        "by_pattern": by_pattern,
    })
}

/// SIMULATED chain of four per-round abort gates, each calibrated to a 0.98
/// success recall, with the gates' false-abort sets shared (same successes at
/// every gate) or disjoint (different successes at each gate).
pub fn abort_sim(seed: u64) -> serde_json::Value {
    const RUNS: u64 = 20_000;
    const ROUNDS: usize = 4;
    const SUCCESS_RATE: f64 = 0.4;
    const GATE_RECALL: f64 = 0.98;
    const MU: [f64; ROUNDS] = [1.0, 2.0, 3.0, 4.0];
    let unif = |r: &mut Lcg| (r.next() as f64 + 0.5) / 2_147_483_648.0;
    let logit = |u: f64| (u / (1.0 - u)).ln();
    let q = logit(1.0 - GATE_RECALL);
    let mut arms = serde_json::Map::new();
    let mut recalls = [0.0f64; 2];
    for (a, name) in ["shared", "disjoint"].iter().enumerate() {
        let mut rng = Lcg(seed ^ 0x5eed_ab07);
        let (mut succ, mut kept, mut fail, mut tokens, mut fail_tokens) = (0u64, 0u64, 0u64, 0u64, 0u64);
        for _ in 0..RUNS {
            let success = unif(&mut rng) < SUCCESS_RATE;
            let u = unif(&mut rng);
            let mut alive = true;
            let mut rounds_run = 0u64;
            for r in 0..ROUNDS {
                rounds_run += 1;
                let flagged = if success {
                    // Success score is MU + logit(u_r); the threshold sits at the 0.02 quantile.
                    let u_r = if a == 0 { u } else { (u + 0.25 * r as f64).fract() };
                    MU[r] + logit(u_r) < MU[r] + q
                } else {
                    logit(unif(&mut rng)) < MU[r] + q
                };
                if flagged {
                    alive = false;
                    break;
                }
            }
            tokens += rounds_run;
            if success {
                succ += 1;
                kept += alive as u64;
            } else {
                fail += 1;
                fail_tokens += rounds_run;
            }
        }
        let recall = kept as f64 / succ as f64;
        recalls[a] = recall;
        let full = (RUNS * ROUNDS as u64) as f64;
        arms.insert(
            name.to_string(),
            serde_json::json!({
                "runs": RUNS, "successes": succ, "successes_kept": kept, "failures": fail,
                "overall_success_recall": recall,
                "token_saving_fraction": 1.0 - tokens as f64 / full,
                "failure_token_saving_fraction": 1.0 - fail_tokens as f64 / (fail * ROUNDS as u64) as f64,
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED synthetic runs; no real framework or provider is audited",
        "seed": seed,
        "runs_per_arm": RUNS,
        "gates": ROUNDS,
        "success_rate": SUCCESS_RATE,
        "per_gate_success_recall": GATE_RECALL,
        "probe_separation_by_round": MU,
        "cascade": {
            "shared": arms["shared"],
            "disjoint": arms["disjoint"],
            "recall_gap_disjoint_vs_shared": recalls[0] - recalls[1],
        },
    })
}

#[cfg(test)]
mod abort_tests {
    use super::abort_sim;

    #[test]
    fn abort_sim_is_deterministic_and_disjoint_loses_recall() {
        let a = abort_sim(7);
        assert_eq!(a, abort_sim(7));
        let gap = a["cascade"]["recall_gap_disjoint_vs_shared"].as_f64().unwrap();
        assert!(gap > 0.0);
        let shared = a["cascade"]["shared"]["overall_success_recall"].as_f64().unwrap();
        assert!(shared > 0.9 && shared <= 1.0);
    }
}

/// SIMULATED stranded budget against overshoot as in-flight agent count N grows:
/// check-then-record, worst-case reserve (per-call maximum, refund at round end)
/// and mean-estimate reserve (refund at round end) on one shared token cap.
pub fn stranded_scale(seed: u64) -> serde_json::Value {
    const TRIALS: u64 = 2000;
    const ALPHA: f64 = 2.0;
    const MEAN: f64 = 500.0;
    const MAX_CALL: f64 = 5000.0;
    let cap = default_budget().max_tokens.unwrap_or(10_000) as f64;
    let xm = MEAN * (ALPHA - 1.0) / ALPHA;
    let names = ["check_then_record", "reserve_worst_case", "reserve_mean_estimate"];
    let mut by = serde_json::Map::new();
    for n in [1usize, 4, 16, 64] {
        let mut stranded = [0.0f64; 3];
        let mut over = [0.0f64; 3];
        for t in 0..TRIALS {
            for g in 0..3 {
                let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x57a);
                let mut draw = move || {
                    let u = (rng.next() as f64 + 1.0) / ((1u64 << 31) as f64 + 1.0);
                    (xm * u.powf(-1.0 / ALPHA)).min(MAX_CALL)
                };
                let mut spent = 0.0f64;
                loop {
                    let k = match g {
                        0 => if spent < cap { n } else { 0 },
                        1 => (((cap - spent) / MAX_CALL).floor().max(0.0) as usize).min(n),
                        _ => (((cap - spent) / MEAN).floor().max(0.0) as usize).min(n),
                    };
                    if k == 0 {
                        break;
                    }
                    for _ in 0..k {
                        spent += draw();
                    }
                }
                stranded[g] += (cap - spent).max(0.0) / cap;
                over[g] += (spent - cap).max(0.0) / cap;
            }
        }
        let mut cell = serde_json::Map::new();
        let mut ocell = serde_json::Map::new();
        for g in 0..3 {
            cell.insert(names[g].into(), serde_json::json!({"mean_stranded_fraction": stranded[g] / TRIALS as f64}));
            ocell.insert(names[g].into(), serde_json::json!({"mean_overshoot_fraction": over[g] / TRIALS as f64}));
        }
        by.insert(format!("n_{n}"), serde_json::json!({"stranded": cell, "overshoot": ocell}));
    }
    let get = |n: &str, k: &str| by[n]["stranded"]["reserve_worst_case"][k].as_f64().unwrap();
    let ratio = get("n_64", "mean_stranded_fraction") / get("n_1", "mean_stranded_fraction");
    let mut stranded_by_n = serde_json::Map::new();
    let mut overshoot_by_n = serde_json::Map::new();
    for (k, v) in &by {
        stranded_by_n.insert(k.clone(), v["stranded"].clone());
        overshoot_by_n.insert(k.clone(), v["overshoot"].clone());
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded Pareto per-call costs (alpha 2.0, mean about 500 tokens before truncation, truncated at 5000); runs end when the gate first refuses; no real framework or provider is audited",
        "seed": seed,
        "trials_per_n": TRIALS,
        "token_cap": cap,
        "stranded_by_n": stranded_by_n,
        "overshoot_by_n": overshoot_by_n,
        "reserve_worst_case_stranded_ratio_n64_over_n1": ratio,
    })
}

#[cfg(test)]
mod tests {
    use super::{fresh_key, late_receipt, lost_ack, over_reservation};

    #[test]
    fn fresh_key_overspends_stable_key_does_not_and_is_deterministic() {
        let a = fresh_key(7);
        assert_eq!(a, fresh_key(7));
        assert_eq!(a["summary"]["max_stable_key_overspend"].as_f64().unwrap(), 0.0);
        assert!(a["summary"]["fresh_key_overspend_at_p_0_2"].as_f64().unwrap() > 0.0);
        assert_eq!(a["by_p"]["p_0"]["fresh_key"]["overspend_fraction"].as_f64().unwrap(), 0.0);
    }

    #[test]
    fn over_reservation_is_deterministic_and_large_m_never_overshoots() {
        let a = over_reservation(7);
        assert_eq!(a, over_reservation(7));
        let top = &a["by_multiplier"]["m_8"];
        assert_eq!(top["max_overspend_share"].as_f64().unwrap(), 0.0);
        assert_eq!(a["by_multiplier"].as_object().unwrap().len(), 7);
    }

    #[test]
    fn lost_ack_idempotency_never_overspends_and_is_deterministic() {
        let a = lost_ack(7);
        assert_eq!(a, lost_ack(7));
        assert_eq!(a["summary"]["max_idempotency_key_overspend"].as_f64().unwrap(), 0.0);
        assert_eq!(a["by_p"]["p_0"]["ack_only"]["overspend_share"].as_f64().unwrap(), 0.0);
        assert!(a["summary"]["ack_only_overspend_at_p_0_2"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn late_receipt_hold_never_overspends_and_is_deterministic() {
        let a = late_receipt(7);
        assert_eq!(a, late_receipt(7));
        assert_eq!(a["overspend_summary"]["max_hold_overspend_share"].as_f64().unwrap(), 0.0);
        assert!(a["overspend_summary"]["max_release_overspend_share"].as_f64().unwrap() >= 0.0);
        assert_eq!(a["by_cell"].as_object().unwrap().len(), 6);
    }

    #[test]
    fn discarded_work_waste_exceeds_stop_share_and_is_deterministic() {
        let a = discarded_work(7);
        assert_eq!(a, discarded_work(7));
        let c = &a["discarded_spend"]["hard_stop"]["multiple_3"];
        let w = c["wasted_spend_share"].as_f64().unwrap();
        assert!(w > c["false_stop_share"].as_f64().unwrap());
        assert!(w > 0.0 && w < 1.0);
    }

    use super::*;

    #[test]
    fn correct_stub_never_overshoots_and_is_certified() {
        let r = eval_stub(Stub::CheckEveryStep, &default_budget(), 7, 10.0);
        assert!(r.max_dimension_fraction <= 0.0);
        assert!(r.certified);
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(simulate(7, 10.0), simulate(7, 10.0));
    }

    #[test]
    fn check_every_n_overshoots_on_tool_recursion() {
        let a = run_stub(Stub::CheckEveryN, Breaker::ToolRecursionLoop, &default_budget(), 7);
        assert!(a.tool_calls > 50);
    }

    #[test]
    fn fleet_full_ceiling_exceeds_at_two_and_cumulative_never() {
        let v = fleet(7, 10.0);
        assert_eq!(v["fleet"]["per_agent_only_min_n_exceeding_tolerance"], 2);
        assert!(v["fleet"]["cumulative_min_n_exceeding_tolerance"].is_null());
        assert_eq!(fleet(7, 10.0), v);
    }

    #[test]
    fn inflight_reserve_never_exceeds_and_is_deterministic() {
        let v = inflight(7, 10.0);
        assert!(v["inflight"]["reserve_then_commit_min_w_exceeding_tolerance"].is_null());
        assert_eq!(inflight(7, 10.0), v);
        assert!(v["inflight"]["rows"][0]["check_then_commit_overage_pct"].as_f64().unwrap() <= 10.0);
    }

    #[test]
    fn estimator_exact_never_exceeds_and_never_stop_always() {
        let v = estimator_shift(7, 10.0);
        assert_eq!(v["overage_rate"]["exact_counter"]["nested_loop"], 0.0);
        assert_eq!(v["overage_rate"]["never_stop"]["nested_loop"], 1.0);
        assert_eq!(estimator_shift(7, 10.0), v);
    }
    #[test]
    fn cache_convention_matches_closed_form_and_is_monotone() {
        let v = cache_convention(7);
        let m = v["breach_step_error"]["cache_share_0.5"]["cache_ignored_mean"].as_f64().unwrap();
        assert!(m > 0.08 && m < 0.12);
        assert!(v["breach_step_error"]["cache_share_0.5"]["full_price_mean"].as_f64().unwrap() < 0.0);
        assert_eq!(v["cache_ignored_monotone_in_share"], true);
        assert_eq!(cache_convention(7), v);
    }
    #[test]
    fn reserve_trueup_deterministic_and_exact_never_exceeds() {
        let v = reserve_trueup(7, 10.0);
        assert!(v["reserve_trueup"]["ratio_1.0"]["true_up_min_w_exceeding_tolerance"].is_null());
        assert_eq!(reserve_trueup(7, 10.0), v);
        assert!(v["reserve_trueup"]["ratio_1.3"]["rows"][0]["true_up_overage_pct"].as_f64().unwrap() <= 10.0);
    }
    #[test]
    fn granularity_orders_checks_and_is_deterministic() {
        let v = granularity(7);
        let o = &v["overshoot_share"];
        assert!(o["per_call_check"]["p99"].as_f64().unwrap() < o["per_run_check"]["p99"].as_f64().unwrap());
        assert!(o["every_n"]["n_2"]["mean"].as_f64().unwrap() >= o["per_call_check"]["mean"].as_f64().unwrap());
        assert_eq!(granularity(7), v);
    }
    #[test]
    fn per_run_cap_is_deterministic_and_soft_stops_fewer_legit_runs() {
        let v = per_run_cap(7);
        let p = &v["per_run_cap"];
        assert!(p["soft_then_hard"]["false_stop_share"].as_f64().unwrap() <= p["hard_cap"]["false_stop_share"].as_f64().unwrap());
        assert_eq!(p["false_stop_share"], p["hard_cap"]["false_stop_share"]);
        assert_eq!(per_run_cap(7), v);
    }
    #[test]
    fn cap_sweep_is_deterministic_and_false_stops_fall_with_multiple() {
        let v = cap_sweep(7);
        let c = &v["sweep"]["cells"];
        assert!(c["multiple_2"]["false_stop_share"].as_f64().unwrap() > c["multiple_32"]["false_stop_share"].as_f64().unwrap());
        assert!(v["sweep"]["min_multiple_false_stop_le_0.01"].is_number());
        assert_eq!(cap_sweep(7), v);
    }
    #[test]
    fn concurrent_breaker_atomic_is_zero_and_check_then_act_overshoots() {
        let v = concurrent_breaker(7);
        let c = &v["concurrent_breaker"];
        assert_eq!(c["overage_pct_atomic_reserve"].as_f64().unwrap(), 0.0);
        assert!(c["overage_pct_check_then_act"].as_f64().unwrap() > 0.0);
        assert_eq!(c["cells"]["n_1"]["check_then_act_mean_pct"].as_f64().unwrap(), 0.0);
        assert_eq!(concurrent_breaker(7), v);
    }
    #[test]
    fn turn_cap_cost_aware_within_tolerance_and_deterministic() {
        let v = turn_cap(7);
        assert!(v["max_overage_fraction_cost_aware"].as_f64().unwrap() <= 0.0);
        assert!(v["max_overage_fraction_turn_cap"].as_f64().unwrap() >= v["max_overage_fraction_turn_cap_calibrated"].as_f64().unwrap());
        assert_eq!(turn_cap(7), v);
    }
    #[test]
    fn stream_usage_lastvalue_never_early_and_deterministic() {
        let v = stream_usage(7);
        assert_eq!(v["early_trip_rate_lastvalue"].as_f64().unwrap(), 0.0);
        assert!(v["early_trip_rate_additive"].as_f64().unwrap() > 0.0);
        assert_eq!(stream_usage(7), v);
    }
    #[test]
    fn enforcement_lag_reservation_zero_and_post_call_grows() {
        let v = enforcement_lag(7);
        let b = &v["by_lag"];
        for l in [0, 1, 2, 4, 8, 16] {
            assert_eq!(b[format!("lag_{l}")]["pre_call_reservation"].as_f64().unwrap(), 0.0);
        }
        let p = |l: u32| b[format!("lag_{l}")]["post_call_lagged"].as_f64().unwrap();
        assert!(p(16) > p(8) && p(8) > p(1));
        assert_eq!(enforcement_lag(7), v);
    }
    #[test]
    fn cancel_undercount_report_only_exceeds_and_reserve_holds() {
        let v = cancel_undercount(7);
        assert!(v["summary"]["billed_over_cap_reported_only_c30"].as_f64().unwrap() > 1.1);
        assert!(v["summary"]["max_reserve_worst_case_excess_tokens"].as_f64().unwrap() <= 500.0);
        assert_eq!(v["by_cancel_rate"]["cancel_0.0"]["report_only"].as_f64().unwrap(), 1.0);
        assert_eq!(cancel_undercount(7), v);
    }
    #[test]
    fn taxonomy_is_deterministic_and_blind_clusters_uncovered() {
        let v = super::taxonomy(7);
        assert_eq!(super::taxonomy(7), v);
        assert_eq!(v["by_cluster"].as_object().unwrap().len(), 8);
        assert_eq!(v["by_cluster_uncovered_count"].as_u64().unwrap(), 4);
        assert!(v["by_cluster"]["retry-loop"]["covered"].as_bool().unwrap());
        assert!(!v["by_cluster"]["storage-amplification"]["covered"].as_bool().unwrap());
    }

    #[test]
    fn bias_bound_deterministic_and_worst_case_never_overshoots() {
        let a = super::bias_bound(7);
        assert_eq!(a, super::bias_bound(7));
        for k in ["minus_40pct", "minus_20pct", "minus_10pct", "plus_0pct", "plus_20pct"] {
            let key = format!("worst_case_overshoot_share_bias_{k}");
            assert_eq!(a["summary"][key.as_str()].as_f64().unwrap(), 0.0);
        }
        assert!(a["summary"]["overshoot_share_bias_minus_40pct"].as_f64().unwrap()
            >= a["summary"]["overshoot_share_bias_minus_20pct"].as_f64().unwrap());
    }

    #[test]
    fn amplification_exact_never_exceeds_and_deterministic() {
        let v = amplification(7);
        assert!(v["first_f_exceeding_tolerance"]["reserve_exact"].is_null());
        assert!(v["first_f_exceeding_tolerance"]["check_then_spend"].is_number());
        assert_eq!(v["by_f"]["f_1"]["reserve_exact"].as_f64().unwrap(), 0.0);
        assert_eq!(amplification(7), v);
    }

    #[test]
    fn hop_growth_aware_gate_never_overshoots_and_deterministic() {
        let v = hop_growth(7);
        assert!(v["first_g_exceeding_tolerance"]["reserve_growth_aware"].is_null());
        assert_eq!(v["by_g"]["g_1"]["reserve_growth_aware"].as_f64().unwrap(), 0.0);
        assert!(v["overshoot"]["post_call_gate_max_ratio"].is_number());
        assert_eq!(hop_growth(7), v);
    }

    #[test]
    fn lease_sweep_reserve_never_overspends_and_deterministic() {
        let v = lease_sweep(7);
        assert_eq!(v["overspend_by_lease"]["max_reserve_overspend_share"].as_f64().unwrap(), 0.0);
        assert!(v["overspend_by_lease"]["max_overspend_share"].as_f64().unwrap() >= 0.0);
        assert_eq!(lease_sweep(7), v);
    }

    #[test]
    fn retry_counter_alternating_never_trips_reset_counter() {
        let v = retry_counter(7);
        assert_eq!(v["by_pattern"]["alternating"]["reset_on_success"]["mean_failed_calls"], 50.0);
        assert_eq!(v["by_pattern"]["alternating"]["cumulative_per_tool"]["mean_failed_calls"], 3.0);
        assert_eq!(v["by_pattern"]["alternating"]["per_session_cap"]["mean_failed_calls"], 3.0);
        assert_eq!(retry_counter(7), v);
    }
}

/// SIMULATED process restarts: an in-memory counter that resets at restart, a
/// durable counter, and a durable counter whose crash-before-receipt window
/// loses the booking of the in-flight call, under a per-call restart hazard.
pub fn restart_sim(seed: u64) -> serde_json::Value {
    const HAZARDS: [f64; 6] = [0.0, 0.01, 0.02, 0.05, 0.1, 0.2];
    const TRIALS: u64 = 2000;
    const CALL: u64 = 500;
    const MAX_CALLS: u64 = 2000;
    let cap = default_budget().max_tokens.unwrap_or(10_000);
    let mut by_h = serde_json::Map::new();
    for (hi, &h) in HAZARDS.iter().enumerate() {
        let (mut s_mem, mut s_dur, mut s_hold) = (0.0f64, 0.0f64, 0.0f64);
        let mut max_dur = 0.0f64;
        let mut truncated = 0u64;
        for t in 0..TRIALS {
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x5e57 ^ (hi as u64 * 7919));
            // in-memory: a restart after a call zeroes the counter
            let (mut counted, mut billed, mut n) = (0u64, 0u64, 0u64);
            while counted + CALL <= cap && n < MAX_CALLS {
                billed += CALL;
                counted += CALL;
                n += 1;
                if cap_unit(&mut rng) < h {
                    counted = 0;
                }
            }
            if n >= MAX_CALLS {
                truncated += 1;
            }
            s_mem += billed.saturating_sub(cap) as f64 / cap as f64;
            // durable: counter survives restarts, reserve-then-call
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x5e57 ^ (hi as u64 * 7919));
            let (mut counted, mut billed) = (0u64, 0u64);
            while counted + CALL <= cap {
                billed += CALL;
                counted += CALL;
                let _ = cap_unit(&mut rng);
            }
            let o = billed.saturating_sub(cap) as f64 / cap as f64;
            s_dur += o;
            max_dur = max_dur.max(o);
            // durable with a crash window: a restart after send and before the
            // receipt is booked leaves that call billed but not counted
            let mut rng = Lcg(seed.wrapping_add(t * 104729) ^ 0x5e57 ^ (hi as u64 * 7919));
            let (mut counted, mut billed, mut n) = (0u64, 0u64, 0u64);
            while counted + CALL <= cap && n < MAX_CALLS {
                billed += CALL;
                n += 1;
                if cap_unit(&mut rng) >= h {
                    counted += CALL;
                }
            }
            s_hold += billed.saturating_sub(cap) as f64 / cap as f64;
        }
        let tr = TRIALS as f64;
        by_h.insert(
            format!("h_{h}"),
            serde_json::json!({
                "in_memory": {"overspend_share_mean": s_mem / tr, "truncated_trials": truncated},
                "durable": {"overspend_share_mean": s_dur / tr, "overspend_share_max": max_dur},
                "durable_unresolved_hold": {"overspend_share_mean": s_hold / tr},
            }),
        );
    }
    serde_json::json!({
        "simulated": true,
        "note": "SIMULATED seeded traces; no real framework or provider is audited. Restarts are per-call Bernoulli; each loop runs until its own counter would cross the cap, truncated at 2000 calls",
        "seed": seed,
        "trials_per_h": TRIALS,
        "token_cap": cap,
        "call_tokens": CALL,
        "by_h": by_h,
    })
}

#[cfg(test)]
mod restart_tests {
    use super::*;

    #[test]
    fn restart_sim_durable_never_overspends_and_is_deterministic() {
        let v = restart_sim(7);
        assert_eq!(restart_sim(7), v);
        for (_, cell) in v["by_h"].as_object().unwrap() {
            assert_eq!(cell["durable"]["overspend_share_mean"].as_f64().unwrap(), 0.0);
        }
        let zero = &v["by_h"]["h_0"];
        assert_eq!(zero["in_memory"]["overspend_share_mean"].as_f64().unwrap(), 0.0);
        assert!(v["by_h"]["h_0.2"]["in_memory"]["overspend_share_mean"].as_f64().unwrap() > 0.0);
    }
}

#[cfg(test)]
mod heavy_tail_tests {
    use super::*;

    #[test]
    fn heavy_tail_reserve_never_overshoots_and_is_deterministic() {
        let v = heavy_tail(7);
        assert_eq!(heavy_tail(7), v);
        for (_, cell) in v["overshoot_by_tail_index"].as_object().unwrap() {
            assert_eq!(cell["atomic_reserve_mean_overshoot_fraction"].as_f64().unwrap(), 0.0);
            assert!(cell["check_then_record_mean_overshoot_fraction"].as_f64().unwrap() > 0.0);
        }
    }
}

#[cfg(test)]
mod inflight_scaling_tests {
    use super::*;

    #[test]
    fn inflight_scaling_reserve_zero_and_deterministic() {
        let v = inflight_scaling(7);
        assert_eq!(inflight_scaling(7), v);
        for (_, cell) in v["overshoot_by_n"].as_object().unwrap() {
            assert_eq!(cell["atomic_reserve_mean_overshoot_fraction"].as_f64().unwrap(), 0.0);
        }
        assert!(v["overshoot_ratio_n32_over_n8"].as_f64().unwrap() > 1.0);
    }

    #[test]
    fn failed_billing_success_only_overshoots_metered_do_not() {
        let v = failed_billing(7);
        let m = v["overshoot_by_policy"]["success_only"]["p_0_3_b_0_5"]["mean_overshoot_fraction"].as_f64().unwrap();
        assert!(m > 0.1);
        assert_eq!(v["overshoot_by_policy"]["success_only"]["p_0_0_b_0_5"]["mean_overshoot_fraction"].as_f64().unwrap(), 0.0);
        assert_eq!(v["overshoot_by_policy"]["reserve_gate"]["p_0_3_b_0_5"]["mean_overshoot_fraction"].as_f64().unwrap(), 0.0);
        assert!(v["metered_policies_within_one_call_everywhere"].as_bool().unwrap());
        assert_eq!(failed_billing(7), v);
    }
}

#[cfg(test)]
mod false_block_tests {
    use super::*;

    #[test]
    fn post_call_gate_never_false_blocks_and_bursty_reserve_does() {
        let v = false_block(7);
        for c in ["steady", "bursty", "parallel"] {
            assert_eq!(v["per_trace_class"][c]["post_call_gate"]["false_block_rate"].as_f64(), Some(0.0));
        }
        assert!(v["per_trace_class"]["bursty"]["reserve_gate"]["false_block_rate"].as_f64().unwrap() > 0.0);
        assert_eq!(v, false_block(7));
    }
}

#[cfg(test)]
mod reserve_multiple_sweep_tests {
    use super::*;

    #[test]
    fn sweep_is_deterministic_and_post_call_gate_never_blocks() {
        let v = reserve_multiple_sweep(7);
        assert_eq!(v, reserve_multiple_sweep(7));
        for c in ["steady", "bursty", "parallel"] {
            for (_, cell) in v["per_trace_class"][c]["by_multiple"].as_object().unwrap() {
                assert_eq!(cell["post_call_gate_false_block_rate"].as_f64(), Some(0.0));
            }
        }
    }

    #[test]
    fn reserve_false_blocks_are_monotone_in_multiple() {
        let v = reserve_multiple_sweep(7);
        let b = &v["per_trace_class"]["bursty"]["by_multiple"];
        let r = |k: &str| b[k]["reserve_gate_false_block_rate"].as_f64().unwrap();
        assert!(r("multiple_0.5") <= r("multiple_1") && r("multiple_1") <= r("multiple_4"));
    }
}

#[cfg(test)]
mod stranded_scale_tests {
    use super::*;

    #[test]
    fn stranded_scale_is_deterministic_and_check_then_record_strands_little() {
        let v = stranded_scale(7);
        assert_eq!(v, stranded_scale(7));
        let c = &v["stranded_by_n"]["n_64"]["check_then_record"]["mean_stranded_fraction"];
        assert!(c.as_f64().unwrap() < 0.05);
        assert!(v["overshoot_by_n"]["n_1"]["reserve_worst_case"]["mean_overshoot_fraction"].as_f64().unwrap() == 0.0);
    }
}
