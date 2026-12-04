# cost_aware_routing

Custom payment-routing rule for a Hyperswitch fork: **pick the cheapest connector that clears a
success-rate floor, degrade gracefully, and explain the choice in a serializable decision trace.**

Built as a self-contained crate so the logic is proven in isolation before being wired into Hyperswitch.

## Run the tests

```bash
cargo test
```

Five tests: happy path, below-floor exclusion (edge), graceful fallback (failure mode), currency guard,
and JSON-trace serialization.

## The rule

For a payment `(BIN, currency, amount)` and a set of candidate connectors:

1. Drop connectors that don't support the currency.
2. Drop connectors below `min_success_rate` (the floor).
3. Pick the cheapest survivor — `fee = amount * percent_bps / 10_000 + flat_fee` (integer minor units).
4. If none clear the floor, fall back to the most reliable connector (don't drop the payment).

Every call returns a `RoutingDecision { chosen, trace }` where `trace` records what happened to each
candidate and why the winner won. Cost table and floor are **config inputs** (`RoutingConfig`), not code.

## Public API

```rust
pub fn decide(
    payment: &PaymentContext,
    health: &[ConnectorHealth],
    config: &RoutingConfig,
) -> RoutingDecision
```

## How this fits the assignment

- `src/lib.rs` — the rule + tests.
- `docs/PLAN.md` — AI-SDLC plan of action (phases, risks, time).
- `docs/DECISIONS.md` — decision log (doubles as the required DECISIONS.md).
- `docs/WORKLOG.md` — how Claude Code was driven, with course-corrections (Loom evidence).
- `docs/CLAUDE_CODE_SETUP.md` + `.claude/` — the commands/settings used to drive the agent.

Integration step (pending): drop this crate into the fork's `crates/` and call `decide()` at Hyperswitch's
connector-selection seam, logging `trace` as JSON. See `.claude/commands/wire-routing.md`.
