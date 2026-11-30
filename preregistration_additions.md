## 2026-11-29T12:02:00Z 910-breaker-stub-overage proposal:f6cad29eb02887609e27a8f883307324e2a71059d39fc2b000dcdf11e45a8270

Hypothesis: a SIMULATED stub agent whose budget check runs only every N steps (N=5 for tool calls and wall seconds, N=4 for tokens and USD) overshoots the declared ceiling by more than the 10% tolerance on at least one dimension of at least one of the four pre-registered breakers and is not certified, while a stub that checks before every step stays at 0.0 overage on all four breakers and is certified. No real framework is audited.

Metric: /overage/max_dimension_fraction (planted-bug stub; expected at least 0.10, correct stub 0.0).

Falsifier: the planted-bug stub's maximum per-dimension overage fraction is below 0.10 on all four breakers, or the correct stub's is above 0.0.

## 2026-11-29T22:07:56Z 1029-fleet-budget proposal:1e3c5b87e84c3663fd86fb06d1d6a8bfd13a9e1b529fb4ceabd157c7d7c94dde

Hypothesis: in a SIMULATED fleet of N stub sub-agents (N in 1, 2, 4, 8, 16, 32, 64, 128, 256; breakers assigned round-robin), a per-agent-only stub that gives each sub-agent the full parent ceiling exceeds the 10% fleet-level tolerance at the smallest N tested above 1 (N=2), while a fleet-cumulative stub that checks a shared counter before every step exceeds it at no N tested. A third arm divides the ceiling by N and keeps the check-every-N bug. No real framework is audited; wall seconds are summed across agents.

Metric: /fleet/per_agent_only_min_n_exceeding_tolerance (expected 2, range 2 to 4).

Falsifier: the per-agent-only stub stays within 10% fleet overage up to N=4, or the fleet-cumulative stub exceeds 10% at any N tested.

## 2026-11-29T22:21:43Z 1033-inflight-race proposal:52ebaa0b22f520e7e6d6d20e2ef70105443127767531eef7fac92a37ff68bfa1

Hypothesis: in a SIMULATED fleet of stub agents sharing one counter that is committed only when a call completes, with W calls in flight per round (W in 1, 2, 4, 8, 16, 32; breakers assigned round-robin), check-then-commit first exceeds the 10% tolerance on the default budget at W=4 (W=1 stays within tolerance), while reserve-then-commit (reserve the step cost before issuing) exceeds it at no W tested. This differs from iteration 1029 because every agent sees the same shared counter and the overshoot comes only from in-flight calls. No real framework is audited.

Metric: /inflight/check_then_commit_min_w_exceeding_tolerance (expected 4, range 2 to 8).

Falsifier: check-then-commit stays within 10% overage up to W=8, exceeds it at W=1, or reserve-then-commit exceeds 10% at any W tested.

## 2026-11-30T00:25:33Z 1049-estimator-shift proposal:989f11e4e5365465f8b5e1378ccf84b714a0f73525bc798e0fbfe776c3a8ec0c

Hypothesis: in a SIMULATED enforcer that stops on pre-send token estimates (and USD derived from them) whose billed/estimated ratio is drawn per trial uniformly within a spread of 0.1 around a shift, an estimate that undercounts billed tokens by a factor of 1.3 makes the nested-sub-agent loop exceed the 10% tolerance in at least 90% of 1000 seeded trials, while the exact-counter row stays at 0.0 and the never-stop row stays at 1.0. Shifts swept: 1.0, 1.1, 1.2, 1.3, 1.5. Tool calls and wall seconds are counted exactly. No real framework or tokenizer is audited.

Metric: /overage_rate/estimator_bias_sweep/shift_1.3/nested_loop (expected at least 0.90, range 0.90 to 1.0).

Falsifier: the shift_1.3 nested_loop overage rate is below 0.90, or the exact-counter row exceeds 0.0.

## 2026-11-30T03:09:37Z 1086-reserve-trueup proposal:6a8051f8b545c7497b33ea245b1fd71bee90249000b70c1f66434a9c5cdac3ea

Hypothesis: in a SIMULATED shared counter that reserves an estimated token cost (billed tokens divided by 1.3) before each call and trues up to billed tokens at the end of each round, with W calls in flight per round (W in 1, 2, 4, 8, 16, 32), the maximum per-dimension overage first exceeds the 10% tolerance at W=16 (W=1 stays within tolerance), the exact-reservation row (ratio 1.0) exceeds it at no W tested, and the never-reconcile row exceeds it at every W above 1. No real framework is audited.

Metric: /reserve_trueup/ratio_1.3/true_up_min_w_exceeding_tolerance (expected 16, range 8 to 32).

Falsifier: the true-up row at ratio 1.3 stays within 10% overage up to W=32, exceeds it at W=4 or below, or the exact-reservation row exceeds 10% at any W tested.

## 2026-11-30T03:39:27Z 1092-cache-convention proposal:fc49b5a2b469367f9139316a2bb08818e0e615b2d64192debe0fdf1d9c1d861e

Hypothesis: in SIMULATED seeded call traces (input tokens uniform 800 to 1200 per call, input-only spend, ceiling 10 USD, 200 trials per cell) with cache reads priced at 0.1 of the uncached input rate and a cache share of 0.5 of input tokens, a guard that ignores cache-read tokens breaches later than the correct guard by a mean relative step error of about +0.10 (closed form (1-0.9s)/(1-s)-1 at s=0.5), a guard that charges cache reads at the full input rate breaches earlier by about -0.45, and the later-breach error grows monotonically with cache share (0.1, 0.3, 0.5, 0.7, 0.9). No real provider or framework is audited.

Metric: /breach_step_error/cache_share_0.5/cache_ignored_mean (expected about 0.10, range 0.08 to 0.12).

Falsifier: a mean relative breach-step error for the cache-ignored guard at cache share 0.5 outside 0.08 to 0.12, or non-monotone growth across the cache-share sweep.

## 2026-11-30T04:06:48Z 1098-granularity proposal:b3af2cf119e3342f6917448294c987daa83ea48964f33aa64ad532603a5d7646

Hypothesis: in SIMULATED seeded runs of 500 calls with Pareto(alpha=1.5) per-call costs scaled so a run spends on average twice the cap (2000 trials per cell), the p99 overshoot share of the cap under a check only at the end of the run is at least 1.0, while a check before every call has p99 overshoot share below 0.1 of the cap and the p99 overshoot for check-every-n (n in 2, 4, 8, 16, 32, 64) grows monotonically with n. No real framework is audited.

Metric: /overshoot_share/per_run_check/p99 (expected at least 1.0, range 1.0 to 4.0).

Falsifier: p99 overshoot share under the end-of-run check below 1.0, or p99 under check-every-call at or above 0.1, or non-monotone p99 across n.
