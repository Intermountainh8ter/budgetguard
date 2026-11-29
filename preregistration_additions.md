## 2026-11-29T12:02:00Z 910-breaker-stub-overage proposal:f6cad29eb02887609e27a8f883307324e2a71059d39fc2b000dcdf11e45a8270

Hypothesis: a SIMULATED stub agent whose budget check runs only every N steps (N=5 for tool calls and wall seconds, N=4 for tokens and USD) overshoots the declared ceiling by more than the 10% tolerance on at least one dimension of at least one of the four pre-registered breakers and is not certified, while a stub that checks before every step stays at 0.0 overage on all four breakers and is certified. No real framework is audited.

Metric: /overage/max_dimension_fraction (planted-bug stub; expected at least 0.10, correct stub 0.0).

Falsifier: the planted-bug stub's maximum per-dimension overage fraction is below 0.10 on all four breakers, or the correct stub's is above 0.0.
