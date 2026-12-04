#!/usr/bin/env bash
# Runs inside the migration_runner container (image: debian:trixie-slim, working_dir /app).
# Invoked by docker-compose.override.yml. curl/postgresql-client are installed by the caller.
set -euo pipefail

export PATH="${HOME}/.cargo/bin:${PATH}"

# Install diesel CLI. TLS to GitHub is intermittently flaky on this network even at MTU 1280
# (curl "(35) unexpected eof"), so retry until the binary is actually present.
for attempt in $(seq 1 8); do
  echo "diesel install attempt ${attempt}/8"
  curl --proto '=https' --tlsv1.2 -LsSf \
    https://github.com/diesel-rs/diesel/releases/download/v2.3.5/diesel_cli-installer.sh | bash || true
  if command -v diesel >/dev/null 2>&1; then echo "diesel installed"; break; fi
  sleep 3
done
command -v diesel >/dev/null 2>&1 || { echo "ERROR: diesel install failed after retries"; exit 1; }

# Run migrations with an EMPTY config so diesel does NOT regenerate schema.rs / apply drop_id.patch
# (that codegen step is only needed to compile the router, which we don't).
: > /tmp/nopatch.toml
diesel migration run \
  --database-url "${DATABASE_URL}" \
  --migration-dir migrations \
  --config-file /tmp/nopatch.toml
echo "MIGRATIONS OK (schema codegen/patch skipped; not needed for prebuilt server image)"

# Seed the payment_callback config row the standalone image validates at startup.
psql "${DATABASE_URL}" -v ON_ERROR_STOP=1 -f /app/local_seed.sql
echo "SEED OK (payment_callback config inserted)"
