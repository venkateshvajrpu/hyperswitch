# DECISIONS.md

> Decision log (ADR-style). Each entry: the decision, the alternatives, and *why*. This doubles as the
> ≤1-page decision doc the brief requires. Honest "what's hacky / what I'd do with 4 more hours" at the bottom.

## D1 — Interpret the brief correctly
**Decision:** The task is to fork **Hyperswitch** and add routing logic — *not* to extend the unrelated
`express_server` Node sample found in the working directory.
**Why:** The PDF brief is explicit. Building on the sample would have been a confident wrong turn.

## D2 — Routing rule = **Cost-aware routing**
**Decision:** Pick the cheapest connector for `(BIN, currency, amount)` that clears a minimum success-rate floor;
degrade gracefully if none clear it.
**Alternatives considered:** time-of-day failover, BIN-based (RuPay domestic), adaptive retry, velocity fraud gate.
**Why cost-aware:** cleanest measurable decision boundary (cost + floor), a natural config-driven abstraction
(so it dodges the "hardcoded `if`" auto-fail), and the easiest to cover with honest happy/edge/failure tests.
Picked exactly one, per the brief ("don't pick three — we score depth").

## D3 — Language = **Rust** (not TypeScript)
**Decision:** Implement inside the Hyperswitch Rust codebase.
**Why:** The brief's "Rust or TypeScript" line means *we won't judge your language skill* — not "swap the stack."
The task says fork Hyperswitch, which is Rust; a TypeScript standalone would read as "didn't actually fork it."
The custom rule is ~150 lines; the agent writes it and the human reviews — language is not the hard part.

## D4 — Environment = **local laptop + Docker**
**Decision:** Build locally (8 GB RAM, ~24 GB free) rather than a cloud machine.
**Why:** Candidate's explicit choice (wanted hands-on Docker experience). Constraint accepted by running stock
Hyperswitch from **prebuilt images** (no full compile) and keeping the custom logic in a small crate.
**Trade-off:** a full in-tree recompile is risky on this hardware; see D5.

## D5 — Integration strategy = **isolated tested module + thin wiring**
**Decision:** Implement the rule as a self-contained crate (`cost_aware_routing`) with its own fast unit tests,
then wire it into Hyperswitch at the single connector-selection call-site with a trace log.
**Why:** De-risks the deadline — the logic is proven before touching the monolith, and only a small surface has
to compile/wire. If full in-tree integration proves too heavy under the clock, the module still stands on its own
tests and this document says so plainly. Working > clever.

## D6 — Cost & floor are **configuration, not code**
**Decision:** `RoutingConfig { min_success_rate, costs[] }` is an input to `decide()`.
**Why:** Adding a connector or repricing fees is a config change, not a code change. This is the
extensibility the brief demands and the specific thing that separates this from the auto-fail `if currency=="INR"`.

## Production instinct (one picked, addressed visibly): **PII in logs**
The decision trace logs the **BIN** (first 6–8 digits) and never the full PAN, CVV, or expiry. BIN is needed for
routing and is not sufficient to reconstruct a card. Money is handled in integer minor units, never floats.

---

## What's hacky / honest caveats
- Success rates and currency support are **supplied to** `decide()`; wiring them to Hyperswitch's real rolling
  success-rate store is part of integration (P4), not yet done.
- Fallback picks the most reliable connector even if its cost is high — acceptable for "don't drop the payment,"
  but a real system might also cap acceptable cost on fallback.

## What I'd do with another 4 hours
- Wire `success_rate` to a live last-N-minutes window (Redis) instead of caller-supplied values.
- Expose the trace via `GET /v1/payments/{id}/routing-trace` (brief bonus) — the trace is already serializable.
- Emit per-connector routing metrics (Prometheus) and add a small load test on the custom path.
