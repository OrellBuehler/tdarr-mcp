# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A STDIO MCP server that exposes the [Tdarr](https://home.tdarr.io/) Server API as tools for AI
agents — libraries, files, nodes and workers, plugins and flows, job reports, statistics, backups
and automations. A Rust crate (ported from TypeScript in 0.3.0) that builds the binary `tdarr-mcp`.
It is distributed three ways: GitHub Release assets, `cargo install --git`, and the npm package
`@orellbuehler/tdarr-mcp`, which bundles the prebuilt binaries for five platforms behind a tiny Node
launcher (`bin/tdarr-mcp.js`). See `README.md` for the tool catalog and env-var reference.

## Commands

```bash
cargo build --release                        # target/release/tdarr-mcp
cargo test                                   # all unit and integration tests
cargo fmt --check                            # cargo fmt to fix
cargo clippy --all-targets -- -D warnings
scripts/check-npm-package.sh                 # needs binaries/linux-x64/tdarr-mcp (see below)
scripts/check-api.sh                         # API contract check against tdarr-openapi.json (see below)
```

Run a single test file or pattern:

```bash
cargo test --test files
cargo test --test files query_table_rejects
```

CI (`.github/workflows/ci.yml`) runs fmt, clippy, test, a build of all five targets (`build.yml`, a
reusable workflow also used by `publish.yml`) and `scripts/check-npm-package.sh`. The same three
local gates run on every commit via [prek](https://github.com/j178/prek) hooks
(`.pre-commit-config.yaml`); run `prek install` once per clone.

`scripts/check-npm-package.sh` packs the npm package, installs it into a scratch project and sends an
`initialize` request through the launcher. Copy a release build to `binaries/linux-x64/tdarr-mcp`
first and delete `binaries/` afterwards (it is gitignored). The package version must equal the
`Cargo.toml` version.

## Disk hygiene

`target/` grows to several GB. When work in this repo is finished, run `cargo clean`, and remove any
temporary worktrees (`git worktree remove`).

## Architecture

Request flow: `main.rs` reads `Config::from_env()`, builds a `Ctx` (the `TdarrClient` plus the
destructive flag), builds the server with `server.rs` and serves it over stdio with `rmcp`.

- **`src/main.rs`** — entry point. Prints the config error to stderr and exits 1 when `TDARR_URL`/
  `TDARR_SERVER` is missing. Stdio transport only (single-user).
- **`src/config.rs`** — reads env. `TDARR_API_KEY` is optional: Tdarr only requires it when the
  server runs with `auth` enabled. Normalizes the base URL; `allow_destructive` comes from
  `TDARR_ALLOW_DESTRUCTIVE`, truthy for `true`/`1`.
- **`src/tdarr/client.rs`** — `TdarrClient`, a thin `reqwest` wrapper. Auth is the `x-api-key`
  header, omitted entirely when no key is set. Responses are parsed as JSON, falling back to text; an
  empty body becomes `{ success: true }`. Redirects are never followed so the API key is never
  forwarded to another origin. Errors on non-2xx carry the response body. Default timeout is 60s,
  because scans and backups are slow. `cruddb()` wraps `/api/v2/cruddb` and drops absent optional
  fields.
- **`src/tdarr/format.rs`** — shared helpers: JS-style JSON number formatting (output must match the
  former Node server byte for byte), `encode_uri_component`, log tailing, and the `summarize_*`
  shapers for files, libraries, flows, nodes and lists.
- **`src/schema.rs`** — a small schema DSL that emits the JSON Schema for `tools/list`, validates
  arguments and reproduces the validation error texts of the former zod-based server.
- **`src/registry.rs`** — `Registry` collects tools (name, description, schema, annotation, handler)
  and `Ctx`. The annotation presets are `Ann::Read`, `Write`, `Idempotent`, `Destructive`; reuse
  them instead of writing annotation objects.
- **`src/server.rs`** — `build_registry` registers the groups in a fixed order (tool order is part
  of the public contract) and `TdarrServer` adapts the registry to `rmcp`.
- **`src/tools/*.rs`** — each module exposes `pub fn register(registry)`. Groups: `system`, `nodes`,
  `libraries`, `files`, `stats`, `plugins`, `flows`, `reports`, `backups`, `automations`, `db`.

### Tdarr API shape

- **Almost every POST body is wrapped in a `data` envelope** — `{ data: { dbID, mode, ... } }`. The
  few that are not (`/api/v2/updater/check`, `/api/v2/public/auth/*`) take the fields at the top
  level. Follow `tdarr-openapi.json` rather than guessing.
- **The API uses `dbID`/`DB` for a library ID and `_id` for a file's full path.** Tool arguments are
  snake_case (`library_id`, `file_id`) and the handler maps them onto the API's own names, so the
  mapping is visible in one place.
- **Several collections are only reachable through `/api/v2/cruddb`** — libraries, flows and
  automations have no dedicated read endpoint, so `list_libraries`, `list_flows` and
  `list_automations` all go through `TdarrClient::cruddb`.
- **Tdarr's file tables are positional**: `table1` transcode queue, `table2` transcode success,
  `table3` transcode error, `table4` health check queue, `table5` health check success, `table6`
  health check error. Say so in the description whenever a tool takes a table name.
- **`tdarr-openapi.json` is the reference spec** (OpenAPI 3, pinned to the Tdarr release in `tdarr-openapi.version`) — consult it when adding tools. It documents paths and
  request bodies but leaves several enum-ish values undocumented (the `client/{clientType}` segment,
  `set-all-status` modes, schedule block identifiers, plugin type filters). Those are typed as free
  strings with a description saying they follow the Tdarr UI, rather than a guessed enum.

## API coverage and drift

- **Where the spec comes from.** Tdarr is mostly closed source and publishes no spec file: the docs
  site only links a ReadMe reference that is an incomplete subset (65 of 125 operations, no version).
  The complete one is what the server itself serves: Tdarr Server answers
  `GET /api/v2/public/api-docs/json` with an OpenAPI 3 document (it is the **Tools → API Docs** page
  of the UI), generated from its route schemas, so it has paths, methods, auth and request body
  schemas (required fields, enums). It has no response schemas to speak of and no `info.version`
  (always `2`), so the version is the Tdarr release: `tdarr-openapi.version` (e.g. `3.13.00`), and
  `tdarr-openapi.json` is byte-for-byte what the release image `ghcr.io/haveagitgat/tdarr:<version>`
  serves. `scripts/fetch-spec.sh <version> <out>` starts that image with Docker and downloads it.
- **Releases** are GitHub releases of `HaveAGitGat/Tdarr` (tag = version, e.g. `3.13.00`, matching
  the ghcr image tag and `https://storage.tdarr.io/versions.json`, the updater's package index).
- With `TDARR_ENDPOINT_LOG` set, the test harness (`Env::call`) logs every request a tool makes
  (method, path, query, body); `tests/server.rs` also logs every registered tool, so a tool no test
  calls shows up. `scripts/api-contract.py` matches that log against the spec and fails for a request
  that is not in the spec, a deprecated operation, a query parameter or JSON body the schema does not
  allow (missing required property, unknown property, wrong type, value outside an enum), a tool no
  test calls, and a spec operation that has neither a tool nor a line in `api-scope.txt`. CI runs it
  after the tests, followed by `scripts/check-openapi.sh` (the pinned file is exactly what the pinned
  release serves, so nobody hand-edits it). Locally run `scripts/check-api.sh`.
- `api-scope.txt` accounts for every operation without a tool: `[out of scope]` (auth, SSO, Tdarr's
  own MCP server, the server-to-node protocol, debug pages) and `[not covered yet]` (the backlog;
  remove a line when a tool covers it). A line is `[METHOD ]path`, `*` matches anything.
  `[spec gaps]` holds the exact problem lines that are the spec's fault (`numberOfNodes` is read by
  `/nodes/ready` but not listed). Stale lines fail.
- Tools that build their path from arguments (`manage_codec_exclusion`) need a test per variant, or
  the other variants count as unused.
- `api-drift.yml` runs weekly and on demand: it compares the pinned spec with the spec of the latest
  GitHub release (`scripts/api-drift.py`) and opens or updates the `api-drift` issue when a newer
  release exists, an operation the tools use changed or was removed, or new operations appeared.
- To move to a new release: `scripts/update-openapi.sh [version]` (prints what changed for the
  operations the tools use), then `scripts/check-api.sh`, give every new operation a tool or a line
  in `api-scope.txt` and adapt the tools whose operations changed.

## Conventions

- **Tool shape:** `registry.tool(name, description, schema, Ann::X, handler)`. A handler returns the
  text of the result or an error; the registry wraps both in the MCP content envelope.
- **Every tool has annotations.** `Ann::Read` for anything that only reads, `Write` for reversible
  changes, `Idempotent` for reversible changes that are safe to repeat, `Destructive` for everything
  behind the gate. `tests/server.rs` fails on a tool without them, and on a `Destructive` tool
  registered above the gate.
- **Destructive tools are opt-in.** Implemented as an early `if !ctx.allow_destructive { return; }`
  in the `register` function, with the gated tools after it, so the gating is one obvious line rather
  than a per-tool condition. Any new tool that deletes data, interrupts work, writes or distributes
  plugin code, or executes something on the host goes below that line.
- **Argument validation the schema cannot express returns an error result before any request** — see
  `manage_library_plugin` requiring `source`+`index` for `add`, and `query_database` requiring
  `doc_id` for `getById`.
- **List tools summarize by default and take a `detailed` flag** for the raw records. Tdarr file
  records carry full ffProbe and MediaInfo payloads, so returning them unfiltered blows up the
  context window.
- **Don't add comments, docstrings, or type annotations** unless they already exist in the file
  you're editing (per global preference).
- **Versions:** the committed version is the placeholder `0.0.0` in `Cargo.toml`, `Cargo.lock` and
  `package.json`; never bump it. A release stamps the real version at build time with
  `scripts/set-version.sh X.Y.Z` (`scripts/check-npm-package.sh` checks both files agree).
- **Secrets:** the repo is public. Never log the API key; only read it from env. Tests use a fake
  `tapi_testkey`.

## Scope

Deliberately excluded — don't add these:

- **User and API key management.** `/api/v2/admin/register`, `/api/v2/admin/reset-password`,
  `/api/v2/public/auth/*` and the `UsersJSONDB`/`ApiKeysJSONDB` collections are off limits;
  `query_database`'s collection enum excludes them and `tests/server.rs` asserts that.
- **Node↔server protocol endpoints.** `get-new-task`, `item-proc-end`, `update-node-relay`,
  `poll-worker-limits`, `log-job-report`, `read-plugin`, `download-plugins`, `nodes/version-check`,
  `file/upload`, `file/download` are how Tdarr's own nodes talk to the server. An agent calling them
  corrupts farm state.
- **Flow authoring.** `list_flows`/`get_flow` are read-only. Flow graphs are node-and-edge documents
  with no published schema; writing one blind through `cruddb` produces a broken flow. Reading and
  explaining them is in scope.
- **`query_database` is read-only** — `getAll`/`getById`/`getByIndex` only. Writes go through the
  dedicated tools so the payload shape is validated and named.

### Gated behind `TDARR_ALLOW_DESTRUCTIVE`

In scope, but only registered when `allowDestructive` is true. Their descriptions must still say
plainly what they destroy so the agent asks first.

- **Destroy data:** `delete_file`, `bulk_delete_files`, `delete_unhealthy_files`,
  `delete_cache_file`, `remove_library_files`, `delete_job_report`, `delete_job_reports`,
  `delete_backup`, `delete_plugin`, and `set_staged_verdict` (accepting a staged transcode replaces
  the original).
- **Interrupt work:** `restart_server`, `relaunch_server`, `restart_ui`, `restart_node`,
  `kill_worker`, `disconnect_node`.
- **Write or distribute plugin code** — plugins are JavaScript the server and every node execute:
  `save_plugin`, `create_plugin`, `copy_community_plugin_to_local`, `update_community_plugins`,
  `sync_plugins_to_nodes`.
- **Execute on the host:** `run_help_command`.

Two tools are registered either way and change behaviour with the flag:

- **`query_table` is read-only by default.** `/api/v2/client/{clientType}` also bulk-writes
  (`opts.setAll` + `opts.updatedObj`, `opts.applyToAllStaged` + `opts.verdict`), so without the flag
  the tool only accepts the `READ_OPTS` allowlist in `tools/files.rs` and rejects every other
  `opts` key before sending anything. It is an allowlist on purpose — the endpoint is undocumented.
- **`check_for_update` only checks by default** — `download_update`/`apply_update` return an error result.

Ordinary reversible writes stay ungated: scans, requeues, schedules, plugin stacks, codec lists,
worker limits, `update_node`, `cancel_worker_item`, `bulk_update_files`, `create_backup`,
`run_automation`.

## Releasing

Actions > Publish > Run workflow > version (or `gh workflow run publish.yml -f version=X.Y.Z`),
from `main`. It builds with that version, tests, publishes to npm (retried on Sigstore flakes), then
creates the tag `vX.Y.Z` and the GitHub release with the binaries. After publishing it installs the
package with `npx` on Linux, macOS and Windows and checks `initialize` and `tools/list`
(`scripts/smoke-test.mjs`). Tick `dry_run` to build, test, `npm publish --dry-run` and smoke-test the
packed tarball without publishing. Drafting a release in the GitHub UI also publishes (version = tag
without the `v`). Dependabot patch and minor PRs merge themselves once CI passes
(`dependabot-automerge.yml`).

## Tests

Integration tests live in `tests/*.rs` (one file per tool group, plus `client.rs` and `server.rs`);
`tests/common/mod.rs` is shared scaffolding. They run a tool group against a `wiremock` upstream:
`default_env(register)` / `env(register, destructive)` build the environment, `e.script(...)` queues
replies (`json_reply`, `text_reply`, `error_reply`), `e.call(name, args)` invokes a tool and
`e.url(i)`/`e.body(i)`/`e.method(i)` read back what was sent. Tool tests assert the exact request path
and body — that mapping from snake_case arguments to Tdarr's field names is the thing most likely to
break. Unit tests for config and formatting sit next to the code.

`tests/server.rs` asserts the **exact list of registered tool names** per group when destructive
tools are off, and the exact list the flag adds, so a new destructive tool added above the gate
fails the test. Update both lists when adding a tool.
