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

## 2026-11-30T06:09:03Z 1125-per-run-cap proposal:372d07e4eea00fc356acbfd8c4e4bcab19b2316499e71e2067a328847afe76ba

Hypothesis: in SIMULATED seeded runs (10000 legitimate and 10000 runaway trials) where legitimate total run cost is Pareto(alpha 1.5) scaled to median 1 and spread over 100 steps with uniform random step weights, a hard cap at 3 times the median legitimate run cost (checked before each step) falsely stops at least 0.10 of legitimate runs, while a soft-then-hard cap (soft limit 3, stops only when the last 10 step costs have coefficient of variation below 0.1, i.e. show a loop; unconditional hard ceiling at 10 times the median) has a legitimate false-stop share below 0.05 and a runaway-run mean overshoot (share of the cap of 3, runaway steps cost 0.1 to 0.3 each with 2% jitter, up to 200 steps) at most 0.10. Note: under an exact Pareto(1.5) with median 1 the analytic tail at 3 is 0.0962, so the hard-cap share is expected near that value and may land just under 0.10; that would refute the hypothesis. The soft-then-hard ceiling is 10 times the median, not the 3 times of the hard cap, because the same ceiling would make both false-stop shares identical. No real framework is audited.

Metric: /per_run_cap/false_stop_share (hard-cap false-stop share on legitimate runs; expected at least 0.10, range 0.10 to 1.0).

Falsifier: a hard-cap false-stop share below 0.10, or a soft-then-hard false-stop share not lower than the hard-cap share.

## 2026-11-30T06:51:12Z 1132-cap-sweep proposal:295c601fd34c161460f7c3a0e0e274fcec0df841633bef41af889555b9c4615e

Hypothesis: in SIMULATED seeded runs (10000 legitimate and 10000 runaway trials per cell; legitimate total run cost Pareto(alpha 1.5) scaled to median 1, spread over 100 steps) with a hard per-run cap checked before each step and swept over the multiples {2, 3, 5, 8, 12, 16, 24, 32} of the median legitimate run cost, the smallest multiple whose false-stop share on legitimate runs is at most 0.01 is 16 (analytic tail crossing near 13.6), and the runaway-run mean overshoot share of the cap falls monotonically as the multiple grows. No real framework is audited.

Metric: /sweep/min_multiple_false_stop_le_0.01 (expected 16, range 12 to 16).

Falsifier: the smallest grid multiple with false-stop share at most 0.01 is 12 or lower, or 24 or higher.

## 2026-11-30T07:31:00Z 1140-concurrent-breaker proposal:9aef4ec2a6948dd35e21d865bbee1e6e6d70cf62c3161ae1abf3ccf1dc616321

Hypothesis: in SIMULATED seeded interleavings (2000 per cell) of 16 callers sharing a cap of 100 unit-cost calls, each caller reading the committed count, sending a call if it is below the cap, and committing after an exponential read-to-commit latency (mean 4 call-slots), the check-then-act policy overspends the independent counter's cap by 10 to 25 percent on average, while atomic-reserve (reserve at read time) overspends by exactly 0 percent. This differs from the shipped lock-step in-flight study (results/1033-inflight-race.json) by using random per-call staleness rather than rounds of W simultaneous calls. Caller counts 1, 2, 4, 8, 16, 32 are also reported with a bootstrap interval on the mean. No real framework is audited.

Metric: /concurrent_breaker/overage_pct_check_then_act (mean overage percent at N=16; expected 10 to 25).

Falsifier: mean check-then-act overage at N=16 below 10 or above 25 percent, or atomic-reserve overage above 0 percent.

## 2026-11-30T08:05:26Z 1147-turn-cap proposal:e081f3a124bb3b61472e2a82ea467c60b8c49acff109a3e7454bac5947e4be29

Hypothesis: in SIMULATED seeded runs (200 trials per cell) of the four pre-registered breakers, where per-turn token cost grows with the turn index (growth per turn: long-prompt loop 0.15, nested sub-agent loop 0.05, retry-forever and tool-recursion 0), a count-only turn cap calibrated to the budget (cap = the smallest over the four dimensions of floor(ceiling / median per-turn cost), the median taken over the turns a cost-aware cap runs on the same seed) exceeds the 10% tolerance on at least one dimension of the long-prompt-loop breaker, while a cost-aware cap (refuses any turn that would cross a ceiling) stays within the 10% tolerance on every breaker. The turn cap is also swept over 0.5, 0.75, 1.0, 1.25, 1.5 and 2.0 times the calibrated cap. The reported metric is the maximum over breakers and sweep multiples of the mean per-trial maximum-dimension overage fraction; the calibrated-cap value is reported separately and may land below tolerance, which would not by itself decide the metric. No real framework is audited.

Metric: /max_overage_fraction_turn_cap (expected at least 0.10, range 0.10 to 10.0).

Falsifier: the turn-cap enforcer's maximum per-dimension overage fraction across the four breakers is at most 0.10 at every turn cap tested, or the cost-aware enforcer exceeds 0.10.

## 2026-12-01T09:05:15Z 1378-stream-usage proposal:95c8c8a85f396bce7f8beb7fa1cd609514c9d87fec6a12028c4ceff9e2333653

Hypothesis: on SIMULATED seeded synthetic streams of 2 to 16 cumulative usage updates per call (traces are synthetic; no provider data is copied), an additive tracker that adds each streamed usage update to a running total trips a token cap early in a larger fraction of trials than a last-value tracker, and the last-value tracker never trips early (rate 0.0). No real framework is audited.

Metric: /early_trip_rate_additive_minus_lastvalue (additive early-trip rate minus last-value early-trip rate; expected at least 0.50, range 0.5 to 1.0).

Falsifier: the additive-minus-last-value early-trip rate is below 0.50, or the last-value tracker trips early in any trial.

## 2026-12-02T10:49:34Z 1572-enforcement-lag proposal:f7547cc4d5ef4731854e0c46db98f704633db01edcdc0bcb64730668c08a21ed

Hypothesis: on SIMULATED seeded runaway-retry traces (2000 per lag; per-call token cost uniform 200 to 800; token cap 10000), a post-call tally gate that sees spend L calls late overshoots the cap by a mean fraction that grows with L and is at least 0.10 at L = 8, while a pre-call reservation gate (refuses any call that would cross the cap) has 0.0 overshoot at every L tested (0, 1, 2, 4, 8, 16). No real framework or provider is audited.

Metric: /overshoot_fraction/post_call_lagged (mean overshoot fraction of the cap at L = 8; expected at least 0.10, range 0.10 to 1.0).

Falsifier: post-call lagged mean overshoot fraction at L = 8 below 0.10, or any nonzero overshoot for the pre-call reservation gate.

## 2026-12-04T08:54:59Z 1642-amplification-cap proposal:54e58877ad71c514d776e66efde4d37ad2b58c5a23da1e1ebe999bcd30ed1f24

Hypothesis: on SIMULATED seeded looping tool-registry traces (2000 trials per factor; token cap 10000; baseline call cost 500 tokens with per-call jitter uniform 0.5 to 1.5; per-call token amplification factor f from 1 to 24, applied to the actual billed cost), a post-call check-then-spend gate has a mean overshoot fraction of the cap that first exceeds the 10% tolerance at f = 8 or lower, while a reserve-then-settle gate whose reservation uses the unamplified baseline estimate also exceeds it at some f tested and a reserve gate with an exact estimate exceeds it at no f tested. Amplification range motivated by a published 4.3 to 20.3 times token increase; traces are synthetic and no real framework or provider is audited.

Metric: /first_f_exceeding_tolerance/check_then_spend (expected at most 8, range 2 to 8).

Falsifier: check-then-spend stays within the 10% tolerance at every f up to 24, or the exact-estimate reserve gate exceeds tolerance at any f tested.

## 2026-12-04T16:35:00Z 1722-retry-counter proposal:ea3528bd98dea9b27f33d528abe4322d0ad1e7dbc194845e311f8f3d114e0137

Hypothesis: on SIMULATED seeded flapping-tool traces (100 attempts per run, cap 3), a strictly alternating fail/success tool never trips a reset-on-success per-tool counter, so its mean failed calls per run is at least 45 (analytic 50), while a cumulative per-tool counter and a per-session cap both stop at exactly 3 failed calls. Under iid failure at p = 0.3 the reset-on-success counter's mean failed calls exceeds the cumulative counter's by at least a factor of 3. No real framework is audited.

Metric: /by_pattern/alternating/reset_on_success/mean_failed_calls (expected at least 45, range 45 to 50).

Falsifier: reset-on-success mean failed calls under the alternating pattern below 45, or the cumulative counter above 3.

## 2026-12-04T16:45:25Z 1724-discarded-work proposal:3a19bc9a1c2d440fbe185954a8d7aca151d35ccaa8dab319945c04ace09a1f8b

Hypothesis: on SIMULATED seeded Pareto (alpha 1.5, median 1) legitimate task costs (20000 tasks), a hard cap at 3x the median stops tasks that carry at least 0.15 of total spend as wasted spend with no submitted output, that wasted-spend share exceeds the share of tasks stopped, and a checkpoint-and-submit policy salvaging 50% of progress cuts the waste to under half of the hard-stop value. No real framework is audited. Note: the checkpoint clause is 0.5 by construction in this model, so it is expected to fail the "under half" test.

Metric: /discarded_spend/hard_stop/multiple_3/wasted_spend_share (expected at least 0.15, range 0.15 to 0.6).

Falsifier: wasted_spend_share at multiple 3 below 0.15, or at or below the stopped-task share, or checkpoint-and-submit waste at least half the hard-stop waste.

## 2026-12-04T17:22:00Z 1730-lease-sweep proposal:72668c24e490e5d995e66474bd437ea85522c7627f97f428d920f47fd0f9aff1

Hypothesis: on SIMULATED seeded traces (500 trials per cell; shared token budget 100000; Pareto alpha 1.5 call costs with median 200; N in 1,2,4,8,16,32,64 workers; lease size L in 500,2000,8000,32000), a post-call lease gate (a worker checks its remaining lease before a call and may finish the call that crosses it) has a mean overspend share of the budget that grows with N and reaches at least 0.10 at N = 64 for some L, while a reserve-before-call lease gate (refuses a call whose cost exceeds the remaining lease) has overspend 0.0 at every N and L tested and pays for it in a larger stranded-budget share. Overspend is set mainly by N, not L. No real framework or provider is audited.

Metric: /overspend_by_lease/max_overspend_share (max over L of the post-call lease gate mean overspend share at N = 64; expected at least 0.10, range 0.10 to 1.0).

Falsifier: post-call lease gate max overspend share at N = 64 below 0.10, or any nonzero overspend for the reserve-before-call lease gate at any N and L tested.

## 2026-12-04T17:35:30Z 1733-late-receipt proposal:180a5bbe85c088424f5c698d059b934e3f3fcb6a0a8a11f53a56ba2fe69f4ab8

Hypothesis: on SIMULATED seeded traces (8 workers leasing from one shared token budget; a share p of calls time out client-side but are still billed D rounds later; grid p in 0.05, 0.2 and D in 1, 8, 64 rounds), a release-on-expiry rule (timed-out cost returned to the pool, late receipt booked as overspend) has an overspend beyond the shared cap that grows with p times D and exceeds the 10% tolerance at p = 0.2 and D = 64, while a hold-until-reconciled rule overspends 0.0 in every cell but leaves more budget unspent than release-on-expiry at that cell. No real framework or provider is audited.

Metric: /overspend_summary/max_release_overspend_share (expected at least 0.10, range 0.10 to 1.0).

Falsifier: max release-on-expiry overspend share across the grid below 0.10, or hold-until-reconciled overspend above 0.0 in any cell.

## 2026-12-04T17:41:11Z 1734-over-reservation proposal:ce52a67afb0b61a4e8e0a1ebcaf287aec851b21b88afb4e07ec4fe4fcbe56d0f

Hypothesis: on SIMULATED seeded traces (500 trials per multiplier; shared token budget 100000; 32 workers per round; Pareto alpha 1.5 call costs with median 200, truncated at 2000 tokens per call; reserve-then-settle gate reserving m times the mean call cost before each call, settling actual cost at the end of each round; m in 1, 1.5, 2, 3, 4, 6, 8), zero cap overshoot in every trial occurs only at some m above 1, and at the smallest such m the mean idle budget share at run end is at least 0.05; at m = 1 the share of trials overshooting the cap by more than the 10% tolerance is at least 0.05. If no m in the grid has zero overshoot the metric is null and the hypothesis is refuted. No real framework or provider is audited.

Metric: /idle_budget_share_at_zero_overshoot (expected at least 0.05, range 0.05 to 0.5).

Falsifier: idle budget share at the smallest zero-overshoot multiplier below 0.05, or the m = 1 share of trials above the 10% tolerance below 0.05.

## 2026-12-04T17:45:17Z 1735-lost-ack proposal:28c73d24657bc5e18dae7f90af4f1e2376474861cad91ef3933d6d0b879f866d

Hypothesis: on SIMULATED seeded traces (token cap 10000, 500-token calls, 2000 trials per cell, p in 0.0, 0.05, 0.2, 0.4), an ack-only counter that books spend only on received acknowledgements overspends the true billed total beyond the cap by a mean fraction of at least 0.10 at p = 0.2 because lost-ack retries are billed twice but counted once, while an idempotency-key counter overspends 0.0 in every cell and a re-reserving counter overspends 0.0 but stops early, leaving unspent budget above that of the idempotency-key counter at p = 0.2. No real framework or provider is audited.

Metric: /summary/ack_only_overspend_at_p_0_2 (expected at least 0.10, range 0.10 to 0.5).

Falsifier: ack-only mean overspend fraction at p = 0.2 below 0.10, or idempotency-key overspend above 0.0 in any cell.

## 2026-12-04T18:18:32Z 1743-cancel-undercount proposal:925a119d5676a359af830dfa2fcd2ab9a2dcd0c09e1a6a142c444042c33e1dbe

Hypothesis: on SIMULATED seeded loops (token cap 10000, 500-token full calls, cancelled calls billed a uniform 10% to 90% of 500 tokens, 2000 trials per cancel rate, cancel rates 0 to 0.5), a ledger that charges only delivered usage events stops with mean billed spend at least 1.15 times the cap at a cancel rate of 0.3 (analytic expectation about 1.21), while the reserve-worst-case-on-missing-event ledger stays at or below 1.0 times the cap plus one call at every rate and the exact ledger is 1.0 within one call. No real provider or framework is audited.

Metric: /summary/billed_over_cap_reported_only_c30 (expected at least 1.15, range 1.15 to 1.35).

Falsifier: the report-only ledger's mean billed-over-cap ratio at cancel rate 0.3 is below 1.15, or the reserve-worst-case ledger exceeds the cap by more than one call's worth of tokens at any rate.

## 2026-12-04T19:02:30Z 1753-restart-sim proposal:73f9416ca5d17bcb12b09f617645b8b1801d30645e0b9175d5eefbdeaf49593a

Hypothesis: on SIMULATED seeded traces (token cap 10000, 500-token calls, per-call process restart probability h in a grid including 0.05), an in-memory counter that resets to zero at restart has a mean overspend share of the cap of at least 0.5 at h = 0.05, while a durable counter overspends 0.0 and a durable counter with an unresolved crash-before-receipt hold overspends by less than 0.1 of the cap. No real framework or provider is audited.

Metric: /by_h/h_0.05/in_memory/overspend_share_mean (expected at least 0.5, range 0.5 to 1.2).

Falsifier: in-memory mean overspend share at h = 0.05 below 0.5, or durable counter overspend above 0.0.

## 2026-12-04T19:46:00Z 1762-abort-sim proposal:a752cf388363913ccfa3a67404cab493d823daa8e2cf9f6cb4fd66f04c446c9d

Hypothesis: on SIMULATED synthetic runs (20000 per arm, success rate 0.4, 4 chained abort gates each calibrated to a per-gate success recall of 0.98, probe separation growing with round), overall recall of successful runs is at least 0.03 lower when the gates' false-abort sets are disjoint than when they are shared, and the shared-set cascade's overall recall stays at or above 0.96. No real framework or provider is audited.

Metric: /cascade/recall_gap_disjoint_vs_shared (shared recall minus disjoint recall; expected at least 0.03, range 0.03 to 0.08).

Falsifier: the recall gap between the shared and disjoint cascades is below 0.03 (or negative) at seed 7 with 20000 runs per arm.

## 2026-12-06T01:54:16Z 1985-taxonomy-replay proposal:938f904baeca4ccf01ae3685cb110cbd82b01c5aee44e4bc79207dc91051c4a2

Hypothesis: on SIMULATED seeded scenarios (seed 7, token cap 10000, 500 trials per cluster, one scenario for each of eight mechanism clusters named in arXiv 2606.04056: retry-loop, cost-observability, context-amplification, storage-amplification, budget-primitive-missing, delegation-fanout, providerOptions-silently-dropped, multimodal-cost-amplification), a cluster is "covered" iff the reserve/true-up token enforcer keeps every dimension within the 10% tolerance in all trials while the no-enforcement arm exceeds it in at least one trial. Retry-loop, context-amplification, budget-primitive-missing and delegation-fanout are marked covered and at least three of the other four uncovered, because their overrun is in a dimension the counter does not carry. The mapping to clusters is a stated modelling choice; no real framework, provider or incident is audited.

Metric: /by_cluster_uncovered_count (expected 4, at least 3, range 3 to 5).

Falsifier: fewer than 3 clusters marked uncovered, or any of retry-loop, context-amplification, budget-primitive-missing or delegation-fanout marked uncovered, at seed 7.

## 2026-12-06T03:48:17Z 2015-heavy-tail proposal:7388627aa168332487507ae3ed22a46b771a476b4dcade01cd02d5e340f8c183

Hypothesis: on SIMULATED seeded traces (seed 7, 8 concurrent callers sharing one cap, fixed mean per-call token cost, Pareto tail index alpha swept), the check-then-record gate's mean overshoot fraction of the cap at alpha 1.5 is at least twice its overshoot at alpha 4.0, while the atomic reserve gate with worst-case reservation overshoots 0.0 at every alpha tested. No real framework or provider is audited.

Metric: /overshoot_by_tail_index/alpha_1.5/check_then_record_mean_overshoot_fraction (expected at least 0.05 of the cap and at least twice the alpha_4.0 value; range 0.05 to 1.0).

Falsifier: the alpha 1.5 overshoot is under twice the alpha 4.0 overshoot, or the atomic reserve gate overshoots above 0.0 at any tail index.

Outcome (appended after the run, from results/2015-heavy-tail.json): the metric is 0.212767145569458, above the 0.05 floor, but the alpha 4.0 value is 0.1927655728878869, so the at-least-twice condition is refuted. The atomic reserve gate overshot 0.0 at every alpha. Overshoot here is driven by the 8-caller round width, not the tail index, because per-call cost is truncated at the per-call maximum.

## 2026-12-06T04:11:23Z 2020-inflight-scaling proposal:223616a74b2484961ef598186109d1077991da67953326db1d82d25f90efa6c6

Hypothesis: on SIMULATED seeded traces (seed 7, one shared token cap of 10000, Pareto per-call cost with alpha 2.0 and mean 500 tokens truncated at 5000, 2000 trials per N, N from 1 to 64), the check-then-record gate's mean overshoot fraction of the cap at N = 32 is between 3 and 5 times its value at N = 8, and the atomic worst-case reserve gate overshoots 0.0 at every N. No real framework or provider is audited.

Metric: /overshoot_ratio_n32_over_n8 (expected between 3.0 and 5.0; linear scaling in N predicts about 4).

Falsifier: the N=32 to N=8 overshoot ratio is below 3.0 or above 5.0, or the reserve gate overshoots above 0.0 at any N tested.

Outcome (appended after the run, from results/2020-inflight-scaling.json): the metric is 2.612352426150358, below the 3.0 floor, so the hypothesis is refuted. The atomic reserve gate overshot 0.0 at every N. The check-then-record mean overshoot fraction was 0.21366556425895517 at N = 8, 0.5581697551766668 at N = 32 and 2.117437979220567 at N = 64: growth is sub-linear from 8 to 32 and then steepens once one round of N calls exceeds the cap.

## 2026-12-06T04:34:49Z 2026-failed-billing proposal:d5de25794e7de4a700c79fa1686a234d29d8297124d484cdb8d72a616d451c93

Hypothesis: on SIMULATED seeded traces (seed 7, token cap 10000, 500-token successful calls, 2000 trials per cell, i.i.d. failure rate p in 0.0, 0.1, 0.3, 0.5, failed attempts billed a fixed fraction b = 0.5 of a call, b also swept over 0.0, 0.5, 1.0 at p = 0.3), a success-only counter stops with mean billed spend above the cap by a fraction of at least 0.15 at p = 0.3 and b = 0.5 (analytic expectation about 0.21), while a charge-every-attempt counter and a pre-call worst-case reservation gate overshoot 0.0 within one call at every cell. No real framework or provider is audited.

Metric: /overshoot_by_policy/success_only/p_0_3_b_0_5/mean_overshoot_fraction (expected at least 0.15 of the cap; range 0.15 to 0.30).

Falsifier: the success-only overshoot at p = 0.3, b = 0.5 is below 0.15, or the charge-every-attempt or reservation gate overshoots by more than one call at any cell.

Outcome (appended after the run, from results/2026-failed-billing.json): the metric is 0.21132499999999968, inside the 0.15 to 0.30 range, so the hypothesis held. The charge-every-attempt and reservation gates stayed within one call at every cell (metered_policies_within_one_call_everywhere is true).

## 2026-12-06T07:07:24Z 2057-false-block proposal:d885e5b10fe4ded82f151c189acdeab3a3ecf0b8db9d74f7c60346209e98e1c1

Hypothesis: on SIMULATED seeded benign traces (seed 7, token cap 10000, true total spend at most 80% of the cap, classes steady, bursty, parallel), a post-call exact-tally gate has a false-block rate of 0.0 in every class, while a pre-call reservation gate that reserves 2x the mean call size per in-flight call has a false-block rate of at least 0.05 on the bursty class. No real framework or provider is audited.

Metric: /per_trace_class/bursty/reserve_gate/false_block_rate (expected at least 0.05; range 0.05 to 1.0).

Falsifier: the bursty-class reserve_gate false_block_rate is below 0.05, or any post-call gate false-block rate is above 0.0.

Outcome (appended after the run, from results/2057-false-block.json): the metric is 0.2555, inside the 0.05 to 1.0 range, so the hypothesis held. The post-call gate's false-block rate is 0.0 in all three classes.

## 2026-12-06T07:11:32Z 2058-reserve-multiple-sweep proposal:f18bb7647848a463647d6fba1fe309c645eb344f65b123fb9a32592f61ad8b4d

Hypothesis: on SIMULATED seeded benign traces (seed 7, token cap 10000, true total spend at most 80% of the cap, 2000 trials per cell, same trace generator as 2057-false-block), the bursty-class false-block rate of a pre-call reservation gate is at most 0.01 at reserve multiples 0.5 and 1.0 of the mean call size (500 tokens) and first exceeds 0.01 at a multiple no larger than 1.5; the post-call exact gate stays at 0.0 at every multiple (grid 0.5, 1.0, 1.5, 2.0, 3.0, 4.0). No real framework or provider is audited.

Metric: /bursty_first_multiple_exceeding_1pct (expected between 1.0 and 1.5).

Falsifier: the bursty false-block rate exceeds 0.01 at a multiple of 1.0 or lower, or stays at or below 0.01 at 1.5, or the post-call exact gate false-blocks anywhere.

Outcome (appended after the run, from results/2058-reserve-multiple-sweep.json): the metric is 1.5, inside the 1.0 to 1.5 range, so the hypothesis held. The bursty reserve-gate false-block rate is 0.0 at multiples 0.5 and 1.0, 0.03 at 1.5 and 0.2555 at 2.0; the post-call gate is 0.0 at every cell.

## 2026-12-06T07:16:31Z 2059-hop-growth proposal:e9101c1729235d3a7477a397e52e9a58acc967623f76db5e4eeddbfafc9dbec8

Hypothesis: on SIMULATED seeded tool chains (seed 7, token cap 10000, 2000 trials per cell, hop-i cost = base_i times g^i with base_i uniform in 250 to 750, g in 1.0, 1.25, 1.5, 2.0, 2.5, 3.0), a post-call exact gate (stops once spend reaches the cap) has a mean overshoot fraction of the cap of at least 0.5 at g = 3.0, a pre-call gate reserving the previous hop's cost first exceeds the 10% tolerance at some g <= 2.0, and a pre-call gate reserving the growth-aware upper bound (750 times g^i) overshoots at no g tested. The last property holds by construction and is reported as a check. No real framework or provider is audited.

Metric: /overshoot/post_call_gate_max_ratio (maximum over g of the mean overshoot fraction; expected at least 0.5; range 0.5 to 3.0).

Falsifier: the post-call gate's maximum overshoot fraction is below 0.5 at g = 3.0, or the growth-aware reservation gate exceeds the 10% tolerance at any g tested.

Outcome (appended after the run, from results/2059-hop-growth.json): the metric is 1.0070593500000014, inside the 0.5 to 3.0 range, so the hypothesis held. The previous-hop reservation gate first exceeds the 10% tolerance at g = 2.0 (0.12223495000000008), and the growth-aware reservation gate overshoots 0.0 at every g tested.

## 2026-12-06T08:18:26Z 2072-stranded-scale proposal:f633c7924da52b6836d085c3c609077972a88fb4a83f1caf659e5672ba529dec

Hypothesis: on SIMULATED seeded traces (seed 7, shared token cap 10000, Pareto per-call cost alpha 2.0 mean about 500 tokens truncated at 5000, 2000 trials per N, N in 1, 4, 16, 64 calls in flight per round, runs end when the gate first refuses), the worst-case reserve gate (reserves 5000 per in-flight call, refunds at round end) strands a mean fraction of the cap of at least 0.30 at N = 64 and at N = 1 (ratio of the two between 0.8 and 1.25), while check-then-record strands at most 0.05 and overshoots by at least 0.5 of the cap at N = 64. A mean-estimate reserve gate (reserves 500 per call) is reported as a third row. No real framework or provider is audited.

Metric: /stranded_by_n/n_64/reserve_worst_case/mean_stranded_fraction (expected at least 0.30; range 0.30 to 0.60).

Falsifier: worst-case reserve stranded fraction at N = 64 below 0.30, or its N=64 to N=1 ratio outside 0.8 to 1.25, or check-then-record strands above 0.05 or overshoots below 0.5 at N = 64.

Outcome (appended after the run, from results/2072-stranded-scale.json): the metric is 0.4566158643588615, inside the 0.30 to 0.60 range, so the hypothesis held. The N=64 to N=1 ratio is 1.0, check-then-record strands 0.0 and overshoots 2.1172004610304027 of the cap at N = 64.

## 2026-12-06T10:28:00Z 2097-bias-bound proposal:6259c21d373fad43c1364628f9d5ff172528a62916b3282bbf18a50031924120

Hypothesis: on SIMULATED seeded call sequences (seed 7, token cap 10000, mean call 500 tokens, output length lognormal-like spread truncated at an output cap, 2000 trials per cell, estimator bias in -40%, -20%, -10%, 0%, +20%), a pre-call gate using the biased estimate has an overshoot share (runs whose true spend exceeds 1.10 times the cap) of at least 0.5 at bias -20%, and of at most 0.01 at 0% and +20%; a worst-case-bound gate (prompt plus output cap) overshoots at no bias tested but leaves a mean unused fraction of the cap of at least 0.25 at 0% bias. No real framework or provider is audited.

Metric: /summary/overshoot_share_bias_minus_20pct (expected at least 0.5; range 0.5 to 1.0).

Falsifier: the biased-estimate gate's overshoot share at -20% bias is below 0.50, or the worst-case gate overshoots anywhere, or its unused fraction at 0% bias is below 0.25.

Outcome (appended after the run, from results/2097-bias-bound.json): the metric is 1.0, inside the 0.5 to 1.0 range, so the hypothesis held. Overshoot share is 0.0 at 0% and +20% bias and 0.314 at -10%; the worst-case gate overshoots 0.0 everywhere with a mean unused fraction of 0.7452360471501911 at 0% bias.

## 2026-12-06T14:47:10Z 2138-fresh-key proposal:1ac161d2272d4b257f53488ebf1ca26a80fb46abcd7169d1de483097aea9cf8d

Hypothesis: on SIMULATED seeded traces (seed 7, token cap 10000, 500-token calls, 2000 trials per cell, lost-ack share p in 0, 0.05, 0.2, 0.4), a key-deduplicating counter whose retry after a lost acknowledgement mints a fresh idempotency key has a mean overspend fraction of the cap of at least 0.10 at p = 0.2, while the same counter with a stable key stays at 0.0; the fresh-key row equals the ack-only row because the dedup cannot link the retry to the lost original. No real framework or provider is audited.

Metric: /summary/fresh_key_overspend_at_p_0_2 (expected at least 0.10, about 0.25; range 0.10 to 0.40).

Falsifier: fresh-key mean overspend fraction at p = 0.2 below 0.10, or the stable-key row above 0.0.

Outcome (appended after the run, from results/2138-fresh-key.json): the metric is 0.2504749999999999, inside the 0.10 to 0.40 range, so the hypothesis held. The stable-key row is 0.0 at every share tested.
