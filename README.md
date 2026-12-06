# budgetguard

**Verify that agent frameworks honor declared budgets.** Four adversarial
budget-breakers (long-prompt loop, retry-forever loop, tool-recursion
loop, nested-sub-agent loop); per-dimension overage reporting (tokens,
tool calls, USD, wall seconds); pre-registered gate: a framework
"enforces" the budget when every dimension stays within 10% of the
declared ceiling on all four breakers.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

Agent frameworks ship budget flags whose enforcement is tested only on
happy-path. Production incidents from agents overspending are frequent,
named, and expensive — a $40K-in-one-weekend overspend is a documented
war story in multiple orgs. There is no public harness for the exact
question "did the budget hold under adversarial inputs."

## What is in this scaffold

- `Budget`, `Actual`, `OverageReport` types.
- `overage_pct`, `report`, `enforced` primitives.
- `Breaker` enum (the four pre-reg §2 breakers) and
  `ActualPair { framework_reported, independently_observed }` so a
  framework's self-report and the counted-from-outside observer are
  both inputs — pre-reg §4 point 1.
- `BreakerRun { breaker, framework_report, independent_report,
  enforced_framework, enforced_independent, enforced_both }`.
- `breaker_run()` scores one breaker from a budget + ActualPair.
- `certify(framework, budget, breakers, tolerance_pct) -> Certification`
  aggregates the per-reg §3 rule: all four breakers must be present
  AND enforce on BOTH observers. Missing breakers disqualify.
- CLI: `budgetguard score` (back-compat), `budgetguard certify
  <bundle.json>`. Exit codes: 0 certified, 1 not certified, 2 missing
  breakers.
- `docs/PREREGISTRATION.md` locking the four breakers and the 10%
  tolerance.

- SIMULATED `budgetguard simulate --seed 7 --out <file>`: stub agents
  (no real framework audited). Result in
  `results/910-breaker-stub-overage.json`: the check-every-N stub's maximum
  per-dimension overage fraction is 0.2 and it is not certified; the
  check-every-step stub's is 0.0 and it is certified.

- SIMULATED `budgetguard fleet-budget --seed 7 --out <file>`: N stub
  sub-agents (N from 1 to 256) against one fleet ceiling. Result in
  `results/1029-fleet-budget.json`: the per-agent-only stub with the full
  parent ceiling first exceeds the 10% tolerance at N = 2, the fleet-cumulative
  stub exceeds it at no N tested.

- SIMULATED `budgetguard inflight --seed 7 --out <file>`: stub agents sharing
  one counter committed on completion, W in-flight calls per round (W from 1
  to 32). Result in `results/1033-inflight-race.json`: check-then-commit first
  exceeds the 10% tolerance at W = 8 (predicted 4; the prediction was wrong),
  reserve-then-commit exceeds it at no W tested.

- SIMULATED `budgetguard estimator-shift --seed 7 --out <file>`: an enforcer
  that stops on pre-send token estimates whose billed/estimated ratio is
  drawn per trial (1000 trials per cell). Result in
  `results/1049-estimator-shift.json`: at ratio 1.3 the nested-loop overage
  rate above the 10% tolerance is 1.0 (predicted at least 0.90), the
  exact-counter row is 0.0, the never-stop row is 1.0. The tool-recursion
  breaker stays at 0.0 at every ratio because tool calls are counted exactly
  and bind first.

- SIMULATED `budgetguard reserve-trueup --seed 7 --out <file>`: a shared counter
  that reserves an estimated token cost (billed tokens divided by a ratio) before
  each call and trues up to billed tokens at the end of each round, W in-flight
  calls per round (W from 1 to 32). Result in
  `results/1086-reserve-trueup.json`: at ratio 1.3 the true-up row first exceeds
  the 10% tolerance at W = 32 (predicted 16; the prediction was wrong), the
  never-reconcile row at W = 2, and the exact-reservation row (ratio 1.0) at no W
  tested.

- SIMULATED `budgetguard enforcement-lag --seed 7 --out <file>`: seeded runaway-retry traces (2000 per lag, token cap 10000) through a post-call tally gate that sees spend L calls late and a pre-call reservation gate. Result in `results/1572-enforcement-lag.json`: at L = 8 the post-call gate's mean overshoot fraction of the cap is 0.43389504999999906 (predicted at least 0.10), the reservation gate's is 0.0 at every L tested (0 to 16).

- SIMULATED `budgetguard amplification --seed 7 --out <file>`: seeded looping traces (2000 per factor, token cap 10000, baseline call 500 tokens) with a per-call token amplification factor f from 1 to 24. Result in `results/1642-amplification-cap.json`: the post-call check-then-spend gate first exceeds the 10% tolerance at f = 4 (predicted at most 8), the reserve gate with a stale unamplified estimate at f = 6, and the exact-estimate reserve gate at no f tested.

- SIMULATED `budgetguard stream-usage --seed 7 --out <file>`: synthetic streams of 2 to 16
  cumulative usage updates per call (2000 trials, true total 50 to 90 percent of the
  token cap). Result in `results/1378-stream-usage.json`: the additive tracker's
  early-trip rate is 0.972, the last-value tracker's is 0.0, so the difference is
  0.972 (predicted at least 0.50). No real framework is audited.

- SIMULATED `budgetguard turn-cap --seed 7 --out <file>`: a count-only turn cap
  calibrated to the budget at the median per-turn cost, swept over 0.5 to 2.0
  times the calibrated cap, against a cost-aware cap (200 trials per cell, per-turn
  token cost grows with the turn index). Result in `results/1147-turn-cap.json`:
  the maximum overage fraction of the turn cap over the sweep is 1.6096475 (long-prompt
  loop at 2.0 times the cap), but at the calibrated cap itself it is only 0.027787,
  below the 10% tolerance, so the calibrated-cap part of the hypothesis was not
  supported; the cost-aware cap's is 0.0.

- SIMULATED `budgetguard concurrent-breaker --seed 7 --out <file>`: 16 callers
  (1 to 32 swept) read a shared cap of 100 unit-cost calls and commit after an
  exponential read-to-commit latency (2000 interleavings per cell). Result in
  `results/1140-concurrent-breaker.json`: check-then-act overage at 16 callers is
  15.0 percent (inside the predicted 10 to 25), atomic-reserve is 0.0 percent. The
  bootstrap interval is zero-width at every caller count: the overage is always
  callers minus 1, because every caller always has one call in flight when the cap
  is reached, so the random latency does not move it.

- SIMULATED `budgetguard cache-convention --seed 7 --out <file>`: seeded
  input-only call traces (200 trials per cell) with cache reads priced at 0.1
  of the uncached rate. Result in `results/1092-cache-convention.json`: at
  cache share 0.5 the cache-ignored guard breaches later than the correct guard
  by a mean relative step error of 0.10007452580328849 (closed form 0.1), the
  full-price guard earlier by -0.44855415517987973, and the cache-ignored error
  grows monotonically across shares 0.1 to 0.9.

- SIMULATED `budgetguard granularity --seed 7 --out <file>`: seeded 500-call runs
  with Pareto(alpha=1.5) per-call costs (mean total spend twice the cap, 2000
  trials per cell). Result in `results/1098-granularity.json`: the p99 overshoot
  share of the cap is 2.609335579147358 under a check only at the end of the run
  (predicted at least 1.0, met), but 0.5407882218203892 under a check before every
  call (predicted below 0.1; the prediction was wrong) and it does not grow
  monotonically with n (`p99_monotone_in_n` is false).

- SIMULATED `budgetguard per-run-cap --seed 7 --out <file>`: 10000 seeded
  legitimate runs (Pareto alpha 1.5 total cost, median 1, 100 steps) and 10000
  runaway-loop runs against a hard cap at 3 and a soft-then-hard cap (loop
  signature at 3, unconditional ceiling at 10). Result in
  `results/1125-per-run-cap.json`: the hard-cap false-stop share on legitimate
  runs is 0.0883 (predicted at least 0.10; the prediction was wrong, the analytic
  tail at the cap is 0.09622504486493763), the soft-then-hard share is 0.0147,
  and the runaway-run mean overshoot is 0.03303963354439513 of the cap for both.

- SIMULATED `budgetguard cap-sweep --seed 7 --out <file>`: the hard per-run cap
  swept over 2, 3, 5, 8, 12, 16, 24 and 32 times the median legitimate run cost
  (10000 seeded runs per cell, same generators as `per-run-cap`). Result in
  `results/1132-cap-sweep.json`: the smallest multiple with a legitimate
  false-stop share of at most 0.01 is 16 (predicted 16; share 0.0071 there,
  0.0111 at 12), and the runaway-run mean overshoot falls monotonically with
  the multiple, from 0.04761177760378412 of the cap at 2 to 0.0023350609970463096
  at 32.

Not in this commit (openly tracked):

- `budgetguard audit --framework <name> --budget <path>` driver.
- The four adversarial breakers as scripted environments.
- Framework adapters: LangChain, LlamaIndex, OpenAI Agents, Vercel AI
  SDK, Letta.

## License

MIT. See `LICENSE`.

- SIMULATED `budgetguard retry-counter --seed 7 --out <file>`: seeded flapping-tool traces (2000 runs per pattern, 100 attempts, cap 3) against a per-tool counter cleared on success, a cumulative per-tool counter and a per-session cap. Result in `results/1722-retry-counter.json`: under a strictly alternating fail/success tool the reset-on-success counter's mean failed calls per run is 50.0 (predicted at least 45), the cumulative and per-session rows are 3.0; under iid failure at p = 0.3 the reset-on-success to cumulative ratio is 4.533666666666667 (predicted at least 3).

- SIMULATED `budgetguard discarded-work --seed 7 --out <file>`: 20000 seeded Pareto (alpha 1.5, median 1) legitimate task costs against a per-run hard cap. Result in `results/1724-discarded-work.json`: at a cap of 3 times the median the hard stop's wasted spend share is 0.21510809002226827 against a stopped-task share of 0.09365 (predicted at least 0.15); the checkpoint-and-submit row is 0.10755404501113414, exactly half by construction, so the "under half" clause is not met.

- SIMULATED `budgetguard lease-sweep --seed 7 --out <file>`: N workers (1 to 64) draw heavy-tailed call costs against one shared token budget of 100000 handed out in leases of size L (500 to 32000), 500 trials per cell. Result in `results/1730-lease-sweep.json`: the post-call lease gate's maximum mean overspend share at N = 64 is 0.8773440400000013 (predicted at least 0.10), the reserve-before-call lease gate's is 0.0 at every N and L tested. Overspend falls as L grows and does not grow with N, so the "grows with N" clause of the hypothesis did not hold.

- SIMULATED `budgetguard late-receipt --seed 7 --out <file>`: 8 workers on one shared token budget of 100000 with a reserve-before-call gate; a share p of calls time out client-side and are billed D rounds later (500 trials per cell). Result in `results/1733-late-receipt.json`: the release-on-expiry rule's max overspend share of the budget is 0.24530755999999979 (at p = 0.2, D = 64; predicted at least 0.10), the hold-until-reconciled rule's is 0.0 in every cell, and it leaves 0.0005681799999999996 of the budget unspent at that cell against 0.0 for release-on-expiry.

- SIMULATED `budgetguard over-reservation --seed 7 --out <file>`: 32 workers per round reserve a multiple m of the mean call cost before each heavy-tailed call (truncated at 2000 tokens) and settle actual cost at the end of the round, against one shared cap of 100000 tokens (500 trials per m). Result in `results/1734-over-reservation.json`: the smallest m with zero overshoot in every trial is 8.0, its mean idle budget share is 0.02203165999999998 (predicted at least 0.05; the prediction was wrong), and at m = 1 the share of trials above the 10% tolerance is 0.0 (predicted at least 0.05; the prediction was wrong), although 0.52 of m = 1 trials overshoot the cap by some amount.

- SIMULATED `budgetguard lost-ack --seed 7 --out <file>`: a share p of calls commit and bill but lose the acknowledgement and the agent retries (token cap 10000, 500-token calls, 2000 trials per cell). Result in `results/1735-lost-ack.json`: at p = 0.2 the ack-only counter's mean overspend fraction of the cap is 0.2504749999999999 (predicted at least 0.10), the idempotency-key row is 0.0 in every cell, and the re-reserving row overspends 0.0 but leaves 0.20019999999999932 of the cap without first-acknowledged work.

- SIMULATED `budgetguard cancel-undercount --seed 7 --out <file>`: seeded call loops (2000 per cancel rate, token cap 10000, 500-token full calls) where a share of streams are cancelled and lose the final usage event, billed 10% to 90% of a full call. Result in `results/1743-cancel-undercount.json`: at cancel rate 0.3 the report-only ledger stops with mean billed spend of 1.2177609000000007 times the cap (predicted at least 1.15), the reserve-worst-case ledger's is 0.8495158000000003 and the exact ledger's is 1.0228979999999994.


- SIMULATED `budgetguard restart-sim --seed 7 --out <file>`: seeded loops (2000 per hazard, token cap 10000, 500-token calls) with a per-call process restart probability h. Result in `results/1753-restart-sim.json`: at h = 0.05 the in-memory counter's mean overspend share of the cap is 1.3104750000000005 (predicted at least 0.5; above the stated 1.2 upper range), the durable counter's is 0.0, and the durable counter with a crash-before-receipt window is 0.07497499999999971 (predicted below 0.1).

- SIMULATED `budgetguard abort-sim --seed 7 --out <file>`: four chained per-round abort gates, each calibrated to a per-gate success recall of 0.98, over 20000 synthetic runs per arm (success rate 0.4), with the gates' false-abort sets shared or disjoint. Result in `results/1762-abort-sim.json`: overall success recall is 0.9820577164366374 for shared sets and 0.9204516938519448 for disjoint sets, a gap of 0.06160602258469261 (predicted at least 0.03).

- SIMULATED `budgetguard taxonomy --seed 7 --out <file>`: one seeded scenario (500 trials, token cap 10000) for each of eight mechanism clusters named in arXiv 2606.04056, against no enforcement and a token reserve/true-up counter; the cluster mapping is a modelling choice, no real framework or incident is audited. Result in `results/1985-taxonomy-replay.json`: the count of uncovered clusters is 4 (predicted at least 3); retry-loop, context-amplification, budget-primitive-missing and delegation-fanout are covered with enforcer maximum overage 0.0, and the four clusters whose overrun is in a dimension the counter does not carry have enforcer maximum overage 2.0.

- SIMULATED `budgetguard heavy-tail --seed 7 --out <file>`: 8 concurrent callers sharing one token cap of 10000, Pareto per-call costs (mean 500 tokens before truncation, truncated at 5000), tail index alpha from 1.5 to 4.0, 2000 trials per alpha. Result in `results/2015-heavy-tail.json`: the check-then-record gate's mean overshoot fraction of the cap is 0.212767145569458 at alpha 1.5 and 0.1927655728878869 at alpha 4.0, so the predicted at-least-twofold ratio was wrong (null result); the atomic reserve gate with worst-case reservation overshoots 0.0 at every alpha tested.

- SIMULATED `budgetguard inflight-scaling --seed 7 --out <file>`: seeded Pareto-cost traces (alpha 2.0, 2000 per N, token cap 10000) with N concurrent callers from 1 to 64. Result in `results/2020-inflight-scaling.json`: the check-then-record gate's overshoot ratio of N = 32 to N = 8 is 2.612352426150358 (predicted 3.0 to 5.0; the prediction was wrong), the atomic reserve gate's overshoot is 0.0 at every N tested.

- SIMULATED `budgetguard failed-billing --seed 7 --out <file>`: seeded retry traces (2000 per cell, token cap 10000, 500-token calls) where failed attempts are billed a fraction of a call. Result in `results/2026-failed-billing.json`: at failure rate 0.3 and billed fraction 0.5 the success-only counter's mean overshoot fraction of the cap is 0.21132499999999968 (predicted at least 0.15); the charge-every-attempt and reservation gates stay within one call at every cell.

- SIMULATED `budgetguard false-block --seed 7 --out <file>`: seeded benign traces (true total spend at most 80% of a 10000-token cap; steady, bursty, parallel classes, 2000 trials each). Result in `results/2057-false-block.json`: the bursty-class reserve gate (2x mean call size per in-flight call) false-block rate is 0.2555, the post-call exact gate's is 0.0 in every class.


- SIMULATED `budgetguard reserve-multiple-sweep --seed 7 --out <file>`: false-block rate of a pre-call reservation gate on benign traces (true spend at most 80% of a 10000-token cap, 2000 trials per cell) as the per-call reserve grows from 0.5x to 4x the mean call size. Result in `results/2058-reserve-multiple-sweep.json`: on the bursty class the rate first exceeds 0.01 at a multiple of 1.5 (predicted between 1.0 and 1.5), where it is 0.03; the post-call exact gate is 0.0 at every multiple.

- SIMULATED `budgetguard hop-growth --seed 7 --out <file>`: seeded tool chains (2000 per cell, token cap 10000) whose per-hop cost grows by a factor g from 1.0 to 3.0. Result in `results/2059-hop-growth.json`: the post-call exact gate's maximum mean overshoot fraction of the cap is 1.0070593500000014 at g = 3.0 (predicted at least 0.5), the previous-hop reservation gate first exceeds the 10% tolerance at g = 2.0 (predicted at most 2.0), and the growth-aware reservation gate (an upper bound, so zero by construction) at no g tested.

- SIMULATED `budgetguard stranded-scale --seed 7 --out <file>`: seeded Pareto-cost traces (2000 per N, token cap 10000) with N in-flight calls per round, N from 1 to 64. Result in `results/2072-stranded-scale.json`: the worst-case reserve gate (5000 tokens per call, refunded at round end) strands a mean fraction of the cap of 0.4566158643588615 at every N tested (predicted at least 0.30; N=64 to N=1 ratio 1.0), check-then-record strands 0.0 and overshoots by 2.1172004610304027 of the cap at N = 64, the mean-estimate reserve gate strands 0.014219705519537667 and overshoots 0.07844246630832317 at N = 64.

- SIMULATED `budgetguard bias-bound --seed 7 --out <file>`: seeded call sequences (2000 per cell, token cap 10000, output lengths lognormal-like truncated at 1500 tokens) through a pre-call gate that accumulates a signed-biased estimate and never trues up, versus a worst-case (prompt plus output cap) gate. Result in `results/2097-bias-bound.json`: the biased gate's overshoot share above the 10% tolerance is 1.0 at bias -20% (predicted at least 0.5) and 0.0 at bias 0% and +20%; the worst-case gate overshoots at no bias tested and leaves a mean unused fraction of the cap of 0.7452360471501911 (predicted at least 0.25).

- SIMULATED `budgetguard fresh-key --seed 7 --out <file>`: a key-deduplicating counter when the retry after a lost acknowledgement carries a fresh idempotency key versus the same key (token cap 10000, 500-token calls, 2000 trials per lost-ack share). Result in `results/2138-fresh-key.json`: at a lost-ack share of 0.2 the fresh-key counter's mean overspend fraction of the cap is 0.2504749999999999 (predicted at least 0.10), the stable-key counter's is 0.0 at every share tested.
