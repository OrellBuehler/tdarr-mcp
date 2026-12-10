#!/usr/bin/env bash
# Writes the OpenAPI spec that Tdarr Server <version> serves to <out>.
# Tdarr publishes no spec file: the server exposes it at /api/v2/public/api-docs/json,
# so this starts the release image (ghcr.io/haveagitgat/tdarr:<version>) and downloads it.
set -euo pipefail

VERSION="${1:?usage: fetch-spec.sh <version> <out>}"
OUT="${2:?usage: fetch-spec.sh <version> <out>}"
IMAGE="${TDARR_IMAGE:-ghcr.io/haveagitgat/tdarr}:$VERSION"
NAME="tdarr-spec-$$"
trap 'docker rm -f "$NAME" > /dev/null 2>&1 || true' EXIT

docker run -d --name "$NAME" -e internalNode=false -p 127.0.0.1::8265 "$IMAGE" > /dev/null
PORT="$(docker port "$NAME" 8265/tcp | head -n1 | sed 's/.*://')"
BASE="http://127.0.0.1:$PORT"

for _ in $(seq 1 90); do
	if curl -fsS -o /dev/null "$BASE/api/v2/status" 2> /dev/null; then
		break
	fi
	sleep 2
done

RUNNING="$(curl -fsS "$BASE/api/v2/status" | python3 -c 'import json, sys; print(json.load(sys.stdin)["version"])')"
if [ "$RUNNING" != "$VERSION" ]; then
	echo "::error::$IMAGE reports version $RUNNING, expected $VERSION"
	exit 1
fi
curl -fsS --retry 3 -o "$OUT" "$BASE/api/v2/public/api-docs/json"
python3 -c 'import json, sys; json.load(open(sys.argv[1]))' "$OUT"
