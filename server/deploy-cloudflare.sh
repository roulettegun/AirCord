#!/bin/sh
# One-command deploy for the AirCord cross-user badge & role registry on
# Cloudflare Workers + D1 (free tier: 100,000 requests/day, no credit card).
#
# After deploying, writes the live HTTPS URL straight into docs/registry.json
# so EVERY installed AirCord client (macOS, Windows, Linux) picks it up
# automatically without rebuilding.
set -eu

cd "$(dirname "$0")"

echo "1/5 Signing in to Cloudflare (opens browser if needed)..."
npx --yes wrangler whoami >/dev/null 2>&1 || npx --yes wrangler login

DB_NAME="aircord-registry"
echo "2/5 Creating (or finding) Cloudflare D1 database '$DB_NAME'..."
DB_ID=$(npx --yes wrangler d1 list --json | node -e '
  const list = JSON.parse(require("fs").readFileSync(0, "utf8"));
  const found = list.find(d => d.name === "aircord-registry");
  if (found) process.stdout.write(found.uuid || found.id || "");
')
if [ -z "$DB_ID" ]; then
  CREATE_OUT=$(npx --yes wrangler d1 create "$DB_NAME")
  echo "$CREATE_OUT"
  DB_ID=$(printf "%s\n" "$CREATE_OUT" | sed -n 's/.*database_id = "\([^"]*\)".*/\1/p' | head -n 1)
fi
if [ -z "$DB_ID" ]; then
  echo "Failed to determine D1 database_id" >&2
  exit 1
fi
echo "    D1 database_id: $DB_ID"

cat > wrangler.toml <<EOF
name = "aircord-registry"
main = "worker.mjs"
compatibility_date = "2025-01-01"

[[d1_databases]]
binding = "DB"
database_name = "${DB_NAME}"
database_id = "${DB_ID}"
EOF

echo "3/5 Applying D1 schema..."
npx --yes wrangler d1 execute "$DB_NAME" --remote --yes --file=schema.sql

echo "4/5 Deploying AirCord registry Worker..."
DEPLOY_OUT=$(npx --yes wrangler deploy)
echo "$DEPLOY_OUT"
WORKER_URL=$(printf "%s\n" "$DEPLOY_OUT" | grep -Eo 'https://[a-zA-Z0-9._-]+\.workers\.dev' | head -n 1)
if [ -z "$WORKER_URL" ]; then
  echo "Deployed, but could not parse workers.dev URL from output above." >&2
  exit 1
fi

echo "5/5 Verifying live registry endpoint: $WORKER_URL"
TEST_KEY="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
curl -sfS -X POST "$WORKER_URL/v1/lookup" \
  -H "Content-Type: application/json" \
  -d "{\"keys\":[\"$TEST_KEY\"]}" | grep -q '"users"'
echo "    Live /v1/lookup verified OK!"

cat > ../docs/registry.json <<EOF
{
  "url": "${WORKER_URL}"
}
EOF
echo ""
echo "Updated ../docs/registry.json -> ${WORKER_URL}"
echo "Commit and push docs/registry.json to main, and every AirCord user on macOS, Windows, and Linux will see each other's AirCord badges/roles immediately!"
