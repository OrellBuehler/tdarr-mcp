#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
VERSION="$(tr -d '[:space:]' < tdarr-openapi.version)"
UPSTREAM="$(mktemp)"
trap 'rm -f "$UPSTREAM"' EXIT

if ! scripts/fetch-spec.sh "$VERSION" "$UPSTREAM"; then
	echo "::error::Could not get the spec of Tdarr $VERSION. Is tdarr-openapi.version a release tag with a ghcr.io/haveagitgat/tdarr image?"
	exit 1
fi

if ! cmp -s "$UPSTREAM" tdarr-openapi.json; then
	echo "::error::tdarr-openapi.json is not the spec of Tdarr $VERSION. Run scripts/update-openapi.sh $VERSION instead of editing it."
	exit 1
fi
echo "tdarr-openapi.json is the spec of Tdarr $VERSION."
