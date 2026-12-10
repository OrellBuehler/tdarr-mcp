#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
export TDARR_ENDPOINT_LOG="$PWD/target/api/requests.log"
rm -f "$TDARR_ENDPOINT_LOG"
cargo test --quiet
python3 scripts/api-contract.py "$@"
