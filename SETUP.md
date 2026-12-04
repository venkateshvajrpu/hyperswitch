# Running this Hyperswitch fork (10-minute onboarding)

Goal: a reviewer goes from `git clone` to a **real test payment** + the **cost-aware routing decision trace**
in under 10 minutes.

## Prerequisites
- **Docker** (Desktop or Engine) with Compose v2. ~15 GB free disk.
- **Rust** (`rustup`) — only to run the custom routing crate's tests/demo, not to build the router.

## 1. Start the stack (one command)

```bash
docker compose up -d
```

This uses prebuilt images (no Rust compile). `docker-compose.override.yml` is auto-merged and applies the
onboarding fixes below. Wait until the server is healthy:

```bash
curl --fail http://localhost:8080/health   # -> "health is good"
```

## 2. See it work (one command)

```bash
./demo.sh
```

It: health-checks the server → discovers the seeded merchant → mints a secret API key → **creates a real
payment** → prints the **cost-aware routing decision trace** for three scenarios.

## 3. The custom logic + its tests

The routing rule lives in the `cost_aware_routing/` crate (a standalone Cargo workspace, kept out of the
heavy Hyperswitch workspace so it tests in seconds):

```bash
cd cost_aware_routing
cargo test                    # 5 tests: happy + edge + failure + 2 safety
cargo run --bin trace_demo    # prints the JSON decision trace
```

What it does, where it plugs into Hyperswitch, and the design trade-offs:
- `cost_aware_routing/README.md` — the rule
- `cost_aware_routing/docs/WIRING.md` — exact call-site in `crates/router/src/core/payments.rs` (`decide_connector`)
- `DECISIONS.md` (repo root) — decisions & honest caveats

---

## Onboarding fixes applied (all in `docker-compose.override.yml`)

Running upstream `main` against the `:standalone` image hit four real issues; each is fixed transparently:

1. **`superposition-init` crashed** — `seed_superposition.sh` has a `#!/bin/bash` shebang and C-style
   `for (( ))` loops but was run with busybox `sh` (`syntax error: bad for loop variable`). → run it with `bash`.
2. **`migration_runner` couldn't download `diesel`/`just` from GitHub** — the default Docker bridge MTU (1500)
   dropped large TLS packets (`curl (35): unexpected eof`) though the host was fine. → set the container
   network **MTU to 1280**.
3. **`migration_runner` failed on a schema patch** — `just migrate` also regenerates `schema.rs` and applies
   `drop_id.patch` (a codegen step needed only to *compile* the router, which we don't). → run `diesel migration
   run` with an empty config (no `print_schema` ⇒ no patch).
4. **Server panicked at startup** — the image requires a `payment_callback` config row per tenant
   (`Required config payment_callback is missing`). → seed it via `local_seed.sql`.

These are environment/version-drift gotchas, not code changes to Hyperswitch itself.

## Useful commands

```bash
docker compose ps                                   # service status
docker logs hyperswitch-hyperswitch-server-1        # server logs (routing decisions logged here)
docker compose down                                 # stop
docker compose down -v                              # stop + wipe DB (fresh start)
```
