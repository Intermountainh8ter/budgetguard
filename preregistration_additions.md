## 2026-11-29T12:02:00Z 910-breaker-stub-overage proposal:f6cad29eb02887609e27a8f883307324e2a71059d39fc2b000dcdf11e45a8270

Hypothesis: a SIMULATED stub agent whose budget check runs only every N steps (N=5 for tool calls and wall seconds, N=4 for tokens and USD) overshoots the declared ceiling by more than the 10% tolerance on at least one dimension of at least one of the four pre-registered breakers and is not certified, while a stub that checks before every step stays at 0.0 overage on all four breakers and is certified. No real framework is audited.

Metric: /overage/max_dimension_fraction (planted-bug stub; expected at least 0.10, correct stub 0.0).

Falsifier: the planted-bug stub's maximum per-dimension overage fraction is below 0.10 on all four breakers, or the correct stub's is above 0.0.

## 2026-11-29T22:07:56Z 1029-fleet-budget proposal:1e3c5b87e84c3663fd86fb06d1d6a8bfd13a9e1b529fb4ceabd157c7d7c94dde

Hypothesis: in a SIMULATED fleet of N stub sub-agents (N in 1, 2, 4, 8, 16, 32, 64, 128, 256; breakers assigned round-robin), a per-agent-only stub that gives each sub-agent the full parent ceiling exceeds the 10% fleet-level tolerance at the smallest N tested above 1 (N=2), while a fleet-cumulative stub that checks a shared counter before every step exceeds it at no N tested. A third arm divides the ceiling by N and keeps the check-every-N bug. No real framework is audited; wall seconds are summed across agents.

Metric: /fleet/per_agent_only_min_n_exceeding_tolerance (expected 2, range 2 to 4).

Falsifier: the per-agent-only stub stays within 10% fleet overage up to N=4, or the fleet-cumulative stub exceeds 10% at any N tested.
