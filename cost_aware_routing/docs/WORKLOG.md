# Claude Code Worklog — how the agent was driven

> Chronological record of the session, with the **course-corrections** called out. The brief scores "real
> driving — planning, course-correction, skill reuse," and the Loom must show at least one rejection moment.
> The 🔴 entries are the on-camera-worthy moments.

## Timeline

1. **Discovery.** Asked the agent to read the assignment PDF. First extraction attempts failed (no PDF tooling);
   course-corrected by installing `poppler` and extracting cleanly. Confirmed the real task = fork Hyperswitch.

2. 🔴 **Rejected the wrong starting point.** The repo on disk was an unrelated `express_server` Node sample.
   Did **not** build on it — recognized the brief points at Hyperswitch instead. (Avoided a confident wrong turn.)

3. **Research.** Had the agent map Hyperswitch: Rust monorepo, `euclid` routing DSL, `decision-engine`,
   prebuilt Docker images for running without compiling.

4. **Decisions.** Drove the agent to lay out trade-offs, then chose: cost-aware rule, Rust, local+Docker,
   isolated-module integration. Recorded in `DECISIONS.md` *before* coding (spec-before-code).

5. 🔴 **Rejected TypeScript.** Considered implementing the rule in TypeScript (more familiar). Pushed back:
   the brief says fork Hyperswitch (Rust); a TS standalone would read as "didn't fork it" and risk the
   auto-fail. Decision: stay in Rust, let the agent write it, human reviews. (Rejected the comfortable-but-wrong
   option.)

6. 🔴 **Rejected a naive design.** Guarded against the brief's explicit auto-fail (`if currency=="INR"`): required
   the cost table and success-rate floor to be **config inputs**, not hardcoded branches. Reshaped the module API
   (`RoutingConfig`) accordingly.

7. **Build.** Agent wrote the `cost_aware_routing` crate + 5 tests (happy / edge / failure / currency / JSON).
   `cargo test` → 5 passed.

8. 🔴 **Rejected a lint warning.** Build flagged `serde_json` as an unused normal dependency (only used in tests).
   Corrected: moved it to `dev-dependencies`. Clean build, no warnings — guards the "no slop" criterion.

9. **Showcase.** Produced this AI-SDLC trail (`PLAN.md`, `DECISIONS.md`, this log) and reusable Claude Code
   commands (see `docs/CLAUDE_CODE_SETUP.md`).

## Environment bring-up (stock Hyperswitch, prebuilt images)

10. **Located the real routing seam** with the Explore sub-agent: `decide_connector()` in
    `crates/router/src/core/payments.rs` (~line 12938), with `BackendInput.payment` carrying amount/currency/
    card_bin. Documented the patch in `docs/WIRING.md` using the real paths/types — not invented.

11. **Debugged four real upstream onboarding failures** to get `docker compose up` working (all fixes in
    `hyperswitch/docker-compose.override.yml` + `local_migrate.sh` + `local_seed.sql`):
    - `superposition-init`: bash `for (( ))` run under busybox `sh` → run with `bash`.
    - `migration_runner`: GitHub TLS drops on default MTU → container network **MTU 1280** + download **retries**
      (the TLS failure is intermittent, so a one-shot download isn't enough).
    - `migration_runner`: `just migrate` also regenerates `schema.rs` + applies `drop_id.patch` (codegen, only
      needed to compile) → run `diesel migration run` with an empty config.
    - server panic `payment_callback config missing` → seed the config row (`local_seed.sql`).

12. 🔴 **Rejected a false "fix."** When the server still reported the config missing after the DB row was
    inserted, did not assume the insert was wrong — diagnosed a **Redis negative-cache**, flushed it, and the
    server came up. (Fix the real cause, not the symptom.)

13. **Proved the working demo.** `./demo.sh`: health ✅ → mint API key (admin-api-key via `Authorization`
    header, discovered by reading `authentication.rs`, not guessed) → **real payment created** → cost-aware
    trace printed. Verified reproducible from a clean `docker compose down -v && up` (server healthy in ~5s).

## Driving principles applied

## Driving principles applied
- **Sub-agents:** Explore to locate code, Plan to design the change (used at integration).
- **Parallel tool calls:** read/inspect multiple files at once rather than serially.
- **Reject, don't hope:** every 🔴 above is an output rejected or redirected with a reason.
- **No slop:** agent reads real files before writing against Hyperswitch internals.
