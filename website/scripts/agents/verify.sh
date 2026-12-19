#!/bin/sh
set -eu
if [ -f void.json ]; then
  set -- dev --config dist/ssr/wrangler.json
else
  set -- pages dev dist/erkamyaman-dev/browser --compatibility-date=2026-02-24
fi
npx --yes wrangler@4.171.1 "$@" --port 8765 > /tmp/agent-worker.log 2>&1 &
worker=$!
trap 'kill "$worker" 2>/dev/null || true' EXIT
curl --retry 25 --retry-delay 2 --retry-connrefused -fsS http://127.0.0.1:8765/robots.txt || { tail /tmp/agent-worker.log; exit 1; }
node scripts/agents/check.mjs http://127.0.0.1:8765 --all
