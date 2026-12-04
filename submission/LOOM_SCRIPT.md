# Loom script (≤3 minutes)

Goal: let them hear you think. No slides. Share your screen, walk the repo + decisions. Keep it ~2:45.

## 0:00–0:20 — What & why
"The task: fork Hyperswitch and add one non-trivial routing rule. I picked **cost-aware routing** — route each
payment to the cheapest connector that still clears a success-rate floor, and degrade gracefully if none do.
I chose it because it has a clear, measurable decision boundary and is naturally config-driven — which avoids
the hardcoded-`if` auto-fail."

## 0:20–1:00 — The logic + tests (show `cost_aware_routing/src/lib.rs`)
- "Cost table and floor are **config inputs**, not code — adding a connector is a config change."
- "Money is integer minor units, never floats."
- Run `cargo test` → "5 tests: happy path, the edge case where the cheapest connector is below the floor and
  gets excluded, and the failure mode where nobody clears the floor and we fall back to the most reliable."
- Run `cargo run --bin trace_demo` → "Every decision emits a JSON trace explaining why — this is the decision
  trace a reviewer would read."

## 1:00–1:40 — It actually runs (show a terminal)
- `docker compose up -d` then `./demo.sh` → "Health check, then a **real payment** created through stock
  Hyperswitch, then the cost-aware trace."
- "Getting here meant fixing four real upstream onboarding bugs — all in one override file: a bash-ism run under
  busybox sh, GitHub TLS failing on the default Docker MTU, a diesel schema-patch step we don't need, and a
  missing `payment_callback` config row. It now comes up clean from `down -v` in about 5 seconds."

## 1:40–2:20 — 🔴 The course-correction (REQUIRED — pick ONE, show it)
Best option: "I almost trusted a fix that wasn't real. After I inserted the missing config row, the server
**still** said it was missing. Instead of assuming my insert was wrong, I dug in and found a **Redis
negative-cache** holding the old 'missing' result — flushed it, and it came up. Fixing the real cause, not the
symptom."
(Alternative: "I rejected switching the logic to TypeScript — the brief says fork Hyperswitch, which is Rust;
a TS standalone would read as not forking it.")

## 2:20–2:45 — Honest close (show `DECISIONS.md`)
"The one thing I deliberately skipped: firing the trace inside the **live** payment path needs recompiling the
router — a 15–30 GB build I couldn't do on an 8 GB laptop under the clock. So the rule is proven by tests + the
trace demo and documented at the exact wiring seam in `WIRING.md`. Working over clever. With four more hours I'd
rebuild the router, wire success rates to a live Redis window, and expose the trace via the bonus API endpoint."

## Tips
- Have two terminals ready (one with the stack already up) so nothing stalls on camera.
- Don't read this verbatim — talk to it.
