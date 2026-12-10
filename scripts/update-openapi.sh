#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
REPO="${TDARR_REPO:-HaveAGitGat/Tdarr}"
TAG="${1:-}"
if [ -z "$TAG" ]; then
	TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | python3 -c 'import json, sys; print(json.load(sys.stdin)["tag_name"])')"
fi
OLD="$(tr -d '[:space:]' < tdarr-openapi.version)"
NEW="$(mktemp)"
trap 'rm -f "$NEW"' EXIT

scripts/fetch-spec.sh "$TAG" "$NEW"

if [ -f target/api/endpoints.json ]; then
	python3 scripts/api-drift.py --pinned tdarr-openapi.json --pinned-label "$OLD" --compare "$NEW" --compare-label "$TAG"
fi

cp "$NEW" tdarr-openapi.json
echo "$TAG" > tdarr-openapi.version
echo "tdarr-openapi.json is now Tdarr $TAG (was $OLD). Run scripts/check-api.sh next."
