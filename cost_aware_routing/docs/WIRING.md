# Wiring cost-aware routing into Hyperswitch

> Exact integration seam, verified against the real Hyperswitch source (not invented). Under the pragmatic-hybrid
> plan we identify and document the patch at the real call-site; the logic itself is proven by the crate's tests
> and `trace_demo`. Recompiling the full router image is out of scope on the local 8 GB / ~11 GB-free machine
> (see `DECISIONS.md` D4/D5).

## The decision point

`decide_connector()` resolves the ordered connector list for a payment, then
`plan_payment_execution_after_routing()` takes `connectors.first()` as the connector actually used, keeping the
rest as fallbacks.

| What | File | Line(s) |
|---|---|---|
| Main router decision (V1) | `crates/router/src/core/payments.rs` | 12698–12969 |
| Eligibility log (insertion point) | `crates/router/src/core/payments.rs` | ~12938 |
| Final pick: `connectors.first()` | `crates/router/src/core/payments.rs` | 13080–13092 |
| Euclid DSL entry (static routing) | `crates/router/src/core/payments/routing.rs` | 1884–2059 |
| `log_connectors()` trace helper | `crates/router/src/core/routing.rs` | 3659–3668 |
| `RoutableConnectorChoice` type | `crates/api_models/src/routing.rs` | 472–478 |
| `BackendInput` / `PaymentInput` (amount, currency, `card_bin`) | `crates/euclid/src/backend/inputs.rs` | 62–70 |

The chosen seam is **line ~12938**, immediately after
`core_routing::log_connectors("eligibility", &final_connectors);` — at this point `final_connectors:
Vec<RoutableConnectorChoice>` is the eligible set, and the payment's `amount` / `currency` / `card_bin` are
reachable via `backend_input.payment`. Reordering this vector reorders which connector `plan_payment_execution_
after_routing()` selects with `.first()`.

## The patch (shape)

Map Hyperswitch's eligible connectors + payment context onto our `decide()` inputs, then reorder
`final_connectors` so the cost-aware winner is first, and log the trace next to the existing `log_connectors`.

```rust
// crates/router/src/core/payments.rs — just after line ~12938
// core_routing::log_connectors("eligibility", &final_connectors);

// 1. Build our inputs from Hyperswitch state.
let payment_ctx = cost_aware_routing::PaymentContext {
    bin: backend_input.payment.card_bin.clone().unwrap_or_default(),
    currency: backend_input.payment.currency.to_string(),
    amount_minor: backend_input.payment.amount.get_amount_as_i64() as u64,
};
// `health` + `config` come from state: success rates from the rolling-window store,
// cost table + floor from configuration (e.g. the superposition config or a routing_config table).
let decision = cost_aware_routing::decide(&payment_ctx, &health, &cost_config);

// 2. Emit the decision trace alongside Hyperswitch's own routing logs.
router_env::logger::info!(
    routing_trace = %serde_json::to_string(&decision.trace).unwrap_or_default(),
    "cost_aware_routing: decision"
);

// 3. Reorder the eligible connectors so the cost-aware winner is tried first.
if let Some(chosen) = decision.chosen.as_deref() {
    final_connectors.sort_by_key(|c| if c.connector.to_string() == chosen { 0 } else { 1 });
}
```

Notes:
- Field accessors (`get_amount_as_i64`, `card_bin`) are named from the Explore pass; confirm exact method names
  against the pinned revision before compiling — do not assume.
- `health` and `cost_config` are the integration glue (success-rate source + config). In this crate they are
  explicit inputs so the rule stays pure and testable; wiring them to live stores is the remaining P4 work.

## Why reorder rather than hard-select
`decide_connector` already returns a *retryable* list (connectors.first() is tried, the rest are fallbacks).
Reordering keeps Hyperswitch's retry/fallback machinery intact while making our cost-aware choice the primary —
a minimal, low-risk change at a single seam.

## Add the crate to the workspace
In the fork, drop this crate at `crates/cost_aware_routing/`, add it to the root `Cargo.toml` `[workspace]
members`, and add `cost_aware_routing = { path = "../cost_aware_routing" }` to `crates/router/Cargo.toml`.
