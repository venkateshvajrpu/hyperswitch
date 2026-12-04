#!/usr/bin/env bash
# One-command demo: prove stock Hyperswitch is live, send a real payment, and show the
# cost-aware routing decision trace.
#
#   ./demo.sh
#
# Prereqs: the stack is up (`docker compose up -d`) and healthy. See SETUP.md.
set -euo pipefail

BASE="${HYPERSWITCH_URL:-http://localhost:8080}"
ADMIN_KEY="${ADMIN_API_KEY:-test_admin}"
PG_CONTAINER="${PG_CONTAINER:-hyperswitch-pg-1}"

echo "==> 1. Health check"
curl -fsS "${BASE}/health" && echo "  (server healthy)"

echo "==> 2. Discover the seeded merchant"
MERCHANT_ID="$(docker exec "${PG_CONTAINER}" psql -U db_user -d hyperswitch_db -tA \
  -c "select merchant_id from merchant_account order by created_at asc limit 1")"
echo "  merchant_id=${MERCHANT_ID}"

echo "==> 3. Mint a secret API key (admin auth)"
API_KEY="$(curl -fsS -X POST "${BASE}/api_keys/${MERCHANT_ID}" \
  -H 'Content-Type: application/json' \
  -H "Authorization: admin-api-key=${ADMIN_KEY}" \
  -H "X-Merchant-Id: ${MERCHANT_ID}" \
  -d '{"name":"cost-aware-demo","expiration":"never"}' \
  | sed -n 's/.*"api_key":"\([^"]*\)".*/\1/p')"
echo "  api_key=${API_KEY:0:12}…"

echo "==> 4. Create a payment (amount 6540 = \$65.40 USD)"
curl -fsS -X POST "${BASE}/payments" \
  -H 'Content-Type: application/json' \
  -H "api-key: ${API_KEY}" \
  -d '{"amount":6540,"currency":"USD","confirm":false,"description":"cost-aware routing demo"}' \
  | sed -n 's/.*"payment_id":"\([^"]*\)".*/  payment_id=\1/p'
echo "  -> payment created (status requires_payment_method)"

echo "==> 5. Cost-aware routing decision trace (the custom logic)"
if command -v cargo >/dev/null 2>&1 && [ -d cost_aware_routing ]; then
  ( cd cost_aware_routing && cargo run --quiet --bin trace_demo )
else
  echo "  (run 'cargo run --bin trace_demo' in the cost_aware_routing crate to see the JSON trace)"
fi

echo "==> DONE."
