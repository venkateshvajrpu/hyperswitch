# Plan of Action — AI-driven SDLC

> How this assignment was decomposed and executed while driving Claude Code as the primary builder.
> This is the "spec before code" artifact — written and committed before the wiring work.

## Objective

Fork [Hyperswitch](https://github.com/juspay/hyperswitch) (Juspay's open-source payments orchestrator, Rust)
and add **one** non-trivial, measurable routing rule — **cost-aware routing** — that is visible in a decision
trace, covered by tests, and runnable by a reviewer in under 10 minutes.

## Methodology (how the agent is used in each phase)

| SDLC phase | Human (driver) | Claude Code (agent) |
|---|---|---|
| Discovery | Read the brief, set constraints, confirm scope | Parse the PDF, research Hyperswitch architecture |
| Decision | Choose the rule, language, environment | Lay out trade-offs; recommend; flag auto-fail risks |
| Spec | Approve the decision log | Draft PLAN/DECISIONS before any code |
| Build (logic) | Review & correct output | Write the Rust module + tests |
| Build (integrate) | Approve the wiring seam | Locate routing call-site (Explore), design change (Plan), wire + trace |
| Verify | Decide "good enough to ship" | Run tests, run a live payment, confirm trace |
| Document | Final honesty pass | Draft README + DECISIONS updates |

Principle: **agent as leverage, not crutch.** Every agent output is reviewed; wrong output is rejected on the
record (see `WORKLOG.md`) rather than committed and hoped for.

## Phases & status

- [x] **P0 — Discovery.** Correctly identified the real task from the brief (it is *not* the unrelated
      `express_server` sample). Researched Hyperswitch: Rust monorepo, `euclid` routing DSL, `decision-engine`.
- [x] **P1 — Decisions.** Rule = cost-aware; language = Rust; env = local laptop + Docker; integration = isolated
      tested module + thin wiring. Recorded in `DECISIONS.md`.
- [x] **P2 — Core logic.** `cost_aware_routing` crate implemented; 5 tests passing (happy + edge + failure +
      2 safety). Config-driven cost table & floor (no hardcoded `if`).
- [x] **P3 — Environment.** Docker installed; stock Hyperswitch running from prebuilt images; fixed 4 upstream
      onboarding bugs (override + scripts); **real test payment created** via `demo.sh`; verified reproducible
      from a clean `down -v && up` (healthy in ~5s).
- [x] **P4 — Integration (documented).** Real seam located (`decide_connector`, payments.rs:~12938); patch
      written in `WIRING.md`. Per the hybrid plan the monolith is not recompiled locally (8 GB/limited disk).
- [x] **P5 — Verify.** Logic verified by crate tests + `trace_demo`; live payment verified against the running
      stock server. Custom-trace-in-live-payment is the one deferred item (documented, needs router rebuild).
- [ ] **P6 — Package.** `hyperswitch/SETUP.md` written; finalize crate README/DECISIONS; move crate into fork; push.
- [ ] **P7 — Submit.** Loom (≤3 min, show a course-correction), self-scorecard, reply on the email thread.
- [ ] **Bonus (if time).** Expose trace via `GET /v1/payments/{id}/routing-trace`; metrics; load test.

## Risk register

| Risk | Likelihood | Mitigation |
|---|---|---|
| Full Rust monolith recompile fills 24 GB disk / blows the clock | High | Run stock from prebuilt images; keep custom logic a small crate; rebuild only the router |
| 8 GB RAM too tight for full Docker stack | Medium | Use Minimal/Standard profile; quit other apps; cap Docker RAM ~5–6 GB |
| Hallucinated Hyperswitch internals ("AI slop" = auto-fail) | Medium | Agent must read real files (Explore) before writing against internals |
| Demo not runnable in <15 min (auto-fail) | Medium | README written & dry-run before submit; module already proven in isolation |
| EOD deadline | — | Logic done first (de-risked); integration is the only remaining variable |

## Time plan (EOD, started ~11:40 IST)

- P2 core logic — done
- P3 environment — ~30 min after Docker is up
- P4 integration — ~30–45 min
- P5 verify — ~15 min
- P6 package — ~20 min
- P7 submit (human) — ~20 min (Loom + scorecard + email)
