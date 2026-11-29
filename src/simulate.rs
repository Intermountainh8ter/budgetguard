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

#[cfg(test)]
mod tests {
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
}
