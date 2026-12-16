# Tdarr MCP Server

[![npm](https://img.shields.io/npm/v/@orellbuehler/tdarr-mcp.svg)](https://www.npmjs.com/package/@orellbuehler/tdarr-mcp)
[![npm downloads](https://img.shields.io/npm/dm/@orellbuehler/tdarr-mcp.svg)](https://www.npmjs.com/package/@orellbuehler/tdarr-mcp)
[![CI](https://github.com/OrellBuehler/tdarr-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/OrellBuehler/tdarr-mcp/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/OrellBuehler/tdarr-mcp)](https://github.com/OrellBuehler/tdarr-mcp/releases)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](./LICENSE)

A [Model Context Protocol](https://modelcontextprotocol.io/) server that puts your
[Tdarr](https://home.tdarr.io/) transcoding farm in reach of an AI agent — libraries, files, nodes
and workers, plugins and flows, job reports and statistics.

Point Claude (or any MCP client) at it and the agent can:

- **See what the farm is doing** — nodes, workers, queues, resource usage, and the live status of
  every library scan.
- **Explain why a transcode failed** — read the job report with the actual ffmpeg command line and
  its error, then the plugin or flow that produced it.
- **Operate the queues** — scan libraries, requeue files, cancel or kill a stuck worker, move worker
  limits, pause a node, run an automation.
- **Work on plugins** — search Community and Local classic plugins, read their source, copy one
  local, edit it, and push the result out to every node.
- **Report on the numbers** — space saved by library, node or plugin; success and error rates over
  time; codec, container and resolution breakdowns.

85 tools (63 by default, 22 more behind an explicit opt-in), a single native binary (via `npx`, a release download or `cargo install`), works with
Claude Code, Claude Desktop, Cursor, and any other MCP client.

## Example prompts

> "Which of my libraries still has the most h264 left, and how much space would transcoding it to
> hevc save based on what I've already converted?"

> "Three files failed to transcode last night. Read their job reports and tell me what they have in
> common."

> "The basement node has been sitting at zero throughput for an hour — figure out whether it's
> stuck, and kill the worker if it is."

> "Explain what my 'Movies' flow actually does, node by node."

> "Copy the HEVC plugin to Local, change the CRF to 22, and sync it to the nodes."

> "Take a database backup, then requeue the whole TV library for a health check."

## Why Rust

An MCP client starts its own copy of the server for every session, so what one server process
costs is paid once per open session. The server was first written in TypeScript for Node.js and is
now a Rust program that builds to a single native binary. There is no JavaScript runtime to start
and no `node_modules` to install, so there is less overhead per process.

Measured on the last Node.js release and on the Rust version named in the table:

|                                    | Node.js (0.2.1) | Rust (0.3.1)     |
| ---------------------------------- | --------------- | ---------------- |
| Time to `initialize` answer        | 242 ms          | 3 ms             |
| Resident memory after `tools/list` | 73 MB           | 6 MB             |
| Installed size                     | 29 MB           | 3.1 MB, one file |

The figures come from one machine (Ryzen 7 5800X3D, Linux x64, Node 22.17) and are the median of 5
runs. Time to `initialize` answer is the time from process start to the answer to the MCP
`initialize` request. Memory is the resident set size (RSS) after a `tools/list` request. Both
versions were started directly, not through `npx`, and the Rust figures are for the code of the
version named in the table. Other hardware will give other numbers.

These savings apply when the MCP client runs the binary itself. With `npx`, the npm process and a
small Node launcher stay running next to the server for the whole session, and it takes longer to
start. For [homeassistant-mcp](https://github.com/OrellBuehler/homeassistant-mcp), a sibling package
with the same launcher, the total was about 175 MB resident (npm about 125 MB, launcher about
45 MB, server about 4 MB) and starting took 1 to 2 s. This was not measured for this package.

`npx` is the convenient option: it needs only Node 18 or newer and no Rust toolchain, and
`npx -y @orellbuehler/tdarr-mcp@latest` picks up new releases. The binary from `cargo install` or a
release download is the lean one: the client runs it directly and no Node process stays behind.

## Install

The server is a single native binary. All three ways below run the same server; they differ in how
it is started and updated (see [Why Rust](#why-rust)).

### npx

Needs Node 18 or newer and no Rust toolchain. The npm package
[`@orellbuehler/tdarr-mcp`](https://www.npmjs.com/package/@orellbuehler/tdarr-mcp) bundles the
binaries for Linux x64 and arm64 (static musl), macOS x64 and arm64, and Windows x64 behind a small
Node launcher.

```bash
claude mcp add tdarr \
  --env TDARR_URL=http://tdarr.local:8265 \
  --env TDARR_API_KEY=tapi_your_api_key \
  -- npx -y @orellbuehler/tdarr-mcp@latest
```

`@latest` makes npx pick up new releases; use `@orellbuehler/tdarr-mcp@X.Y.Z` to stay on one
version.

### cargo install

Needs Rust 1.85 or newer. The package is not on crates.io, so install it from GitHub:

```bash
cargo install --git https://github.com/OrellBuehler/tdarr-mcp
```

This builds the current `main` and puts `tdarr-mcp` in `~/.cargo/bin`. Register the binary by its
absolute path, because an MCP client may not have that directory on its `PATH`:

```bash
claude mcp add tdarr \
  --env TDARR_URL=http://tdarr.local:8265 \
  --env TDARR_API_KEY=tapi_your_api_key \
  -- "$HOME/.cargo/bin/tdarr-mcp"
```

To build a release instead of `main`, add `--tag vX.Y.Z`. To update, run the same command again,
with `--force` if cargo reports that the package is already installed. A build from git can report
version 0.0.0, because the version is only stamped at release time.

### Prebuilt binary

Download `tdarr-mcp-<platform>` (`.exe` on Windows; platforms are `linux-x64`, `linux-arm64`,
`darwin-x64`, `darwin-arm64`, `win32-x64`) from the
[GitHub Releases](https://github.com/OrellBuehler/tdarr-mcp/releases) page, check it against
`SHA256SUMS`, make it executable (`chmod +x`) and register its path. Like the `cargo install`
binary, it runs without Node.

```bash
sha256sum --check --ignore-missing SHA256SUMS
chmod +x tdarr-mcp-linux-x64

claude mcp add tdarr \
  --env TDARR_URL=http://tdarr.local:8265 \
  --env TDARR_API_KEY=tapi_your_api_key \
  -- /path/to/tdarr-mcp-linux-x64
```

See [Usage with Claude Code](#usage-with-claude-code) for the equivalent JSON config. For any other
MCP client, run the binary (or `npx -y @orellbuehler/tdarr-mcp@latest`) with `TDARR_URL` set in the
environment.

## Getting an API key

`TDARR_API_KEY` is only needed if your server runs with authentication enabled (the Tdarr Server
`auth` config/env variable set to `true`). If it does:

1. Sign in to the Tdarr web UI.
2. Go to **Tools → API Keys** and create a key.
3. Copy the key — it starts with `tapi_` — and treat it like a password.

The key is sent as the `x-api-key` header on every request. If your server has authentication
turned off, `TDARR_API_KEY` can stay unset and everything works.

**Turn Tdarr authentication on and set `TDARR_API_KEY`.** Without `auth`, anyone who can reach the
Tdarr port can call every endpoint this server wraps — including the ones that delete media, write
plugin code and run commands on the host — with no credentials at all. The opt-in below only limits
what the agent is offered; it does not protect the Tdarr API itself.

## Configuration

| Variable                  | Required | Description                                                                                                           |
| ------------------------- | -------- | --------------------------------------------------------------------------------------------------------------------- |
| `TDARR_URL`               | yes\*    | Base URL of Tdarr Server, e.g. `http://tdarr.local:8265`.                                                             |
| `TDARR_SERVER`            | no       | Alias for `TDARR_URL`. Used if `TDARR_URL` is unset.                                                                  |
| `TDARR_API_KEY`           | no       | API key from Tools → API Keys. Only needed when `auth` is enabled.                                                    |
| `TDARR_ALLOW_DESTRUCTIVE` | no       | Set to `true` or `1` to register the destructive tools. Off by default — see [Destructive tools](#destructive-tools). |

\* Either `TDARR_URL` or `TDARR_SERVER` must be set. A missing scheme is treated as `http://`, and
trailing slashes are stripped.

## Destructive tools

Since 0.2.0 the tools that delete data, interrupt running work, write or distribute plugin code, or
run a command on the server are **not registered** unless `TDARR_ALLOW_DESTRUCTIVE` is `true` or `1`.
They are marked † in the [tool catalog](#tools):

- **Delete data:** `delete_file`, `bulk_delete_files`, `delete_unhealthy_files`, `delete_cache_file`,
  `remove_library_files`, `delete_job_report`, `delete_job_reports`, `delete_backup`,
  `delete_plugin`.
- **Replace or discard media:** `set_staged_verdict` (accepting a staged transcode replaces the
  original file).
- **Interrupt work:** `restart_server`, `relaunch_server`, `restart_ui`, `restart_node`,
  `kill_worker`, `disconnect_node`.
- **Write or distribute plugin code** (plugins are JavaScript that Tdarr executes on the server and
  every node): `save_plugin`, `create_plugin`, `copy_community_plugin_to_local`,
  `update_community_plugins`, `sync_plugins_to_nodes`.
- **Run a command on the server:** `run_help_command`.

Two tools stay registered but are restricted without the flag:

- `query_table` is read-only. Its `opts` only accepts `table`, `property`, `fileMedium`, `detail`,
  `dbID` and `csv`; the endpoint's bulk-write options (`setAll`, `updatedObj`, `applyToAllStaged`,
  `verdict`) are rejected before any request is sent.
- `check_for_update` only checks. `download_update` and `apply_update` are rejected.

Every tool also carries MCP annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`), so a
client can ask for confirmation on the ones that change something.

### Upgrading from 0.1.x

**Breaking:** the 22 tools above disappear until you add `TDARR_ALLOW_DESTRUCTIVE=true` to the
server's environment, and `query_table` / `check_for_update` lose their write paths.

### Upgrading from 0.2.x

The server is now a native Rust binary with the same tools, schemas and behaviour. The `npx`
command is unchanged and now only needs Node 18 as a launcher; nothing else changes for clients.

## Usage with Claude Code

`claude mcp add` (see [Install](#install)) registers the server for you. The equivalent JSON for a
project `.mcp.json`, or under `mcpServers` in `~/.claude.json`, with `npx`:

```json
{
  "mcpServers": {
    "tdarr": {
      "command": "npx",
      "args": ["-y", "@orellbuehler/tdarr-mcp@latest"],
      "env": {
        "TDARR_URL": "http://tdarr.local:8265",
        "TDARR_API_KEY": "tapi_your_api_key"
      }
    }
  }
}
```

With the `cargo install` binary or a download, set `command` to its absolute path and drop `args`:

```json
{
  "mcpServers": {
    "tdarr": {
      "command": "/home/you/.cargo/bin/tdarr-mcp",
      "env": {
        "TDARR_URL": "http://tdarr.local:8265",
        "TDARR_API_KEY": "tapi_your_api_key"
      }
    }
  }
}
```

Restart Claude Code and the tools are available immediately. Verify with `claude mcp list` (should
show `tdarr ✓ connected`) or `/mcp` inside a session. Claude Desktop uses the same shape in
`claude_desktop_config.json`.

## Tools

85 tools in 11 groups, over the [Tdarr API](https://docs.tdarr.io/docs/api/). Tools marked † are only
registered with `TDARR_ALLOW_DESTRUCTIVE=true`.

**System** (13)

| Tool                    | Description                                                           |
| ----------------------- | --------------------------------------------------------------------- |
| `get_status`            | Version, build date, uptime, OS. Also the connectivity/API-key check. |
| `get_server_time`       | Server clock, for interpreting the epoch timestamps on file records.  |
| `get_server_log`        | Server log, tailed to the last N lines.                               |
| `get_resource_stats`    | Live CPU, memory and heap usage of the server.                        |
| `get_db_statuses`       | Status of the Tdarr databases.                                        |
| `get_process_info`      | Process tree of server and nodes — finds stuck ffmpeg children.       |
| `get_performance_stats` | Internal timings, for diagnosing a slow server.                       |
| `check_for_update`      | Check for a Tdarr update. Download and apply need the opt-in.         |
| `get_package_index`     | Versions the updater can install.                                     |
| `relaunch_server` †     | Relaunch to finish applying a downloaded update.                      |
| `restart_server` †      | Restart Tdarr Server. Interrupts running workers.                     |
| `restart_ui` †          | Restart just the web UI process.                                      |
| `run_help_command` †    | Run `ffmpeg`/HandBrake help to check which encoders actually exist.   |

**Nodes & workers** (9)

| Tool                     | Description                                                          |
| ------------------------ | -------------------------------------------------------------------- |
| `list_nodes`             | Connected nodes: name, paused state, worker limits, running workers. |
| `get_node_log`           | A node's log, tailed to the last N lines.                            |
| `get_dispatch_readiness` | Whether the server is ready to dispatch tasks.                       |
| `update_node`            | Change node settings — pause, rename, reprioritize.                  |
| `alter_worker_limit`     | Move a worker-pool limit up or down by one.                          |
| `cancel_worker_item`     | Cancel the current item; the worker keeps running.                   |
| `kill_worker` †          | Kill a wedged worker outright.                                       |
| `restart_node` †         | Restart a node process.                                              |
| `disconnect_node` †      | Force-disconnect a node that is gone but still listed.               |

**Libraries** (13)

| Tool                     | Description                                                        |
| ------------------------ | ------------------------------------------------------------------ |
| `list_libraries`         | Libraries with ID, folder, priority, plugin stack or flow.         |
| `get_library`            | One library's full settings record.                                |
| `scan_library`           | Start a `scanFindNew`, `scanFresh` or `scanFolderWatcher` scan.    |
| `get_scanner_status`     | Progress of a running scan.                                        |
| `kill_scanner`           | Stop a scan mid-run.                                               |
| `remove_library_files` † | Clear a library's file records. Files on disk are untouched.       |
| `toggle_folder_watch`    | Enable/disable folder watching for one folder.                     |
| `toggle_schedule`        | Turn a range of schedule blocks on or off.                         |
| `update_schedule_block`  | Toggle a single schedule block.                                    |
| `manage_library_plugin`  | Add, remove or enable/disable a plugin in a classic stack.         |
| `manage_codec_exclusion` | Manage the basic transcode video/audio codec include/exclude list. |
| `list_subdirectories`    | Browse folders as Tdarr Server sees them.                          |
| `verify_folder_exists`   | Check a path is readable by the server.                            |

**Files** (15)

| Tool                       | Description                                                       |
| -------------------------- | ----------------------------------------------------------------- |
| `search_files`             | Search the file database by name substring and size.              |
| `get_file`                 | One file's full record — ffProbe, MediaInfo, history.             |
| `query_table`              | Low-level paginated UI table query. Read-only without the opt-in. |
| `rescan_file`              | Refresh one file's scan data.                                     |
| `scan_file_details`        | Run ExifTool / MediaInfo / closed-caption scans on any path.      |
| `create_sample`            | Make a 30 second sample for testing a plugin stack or flow.       |
| `requeue_files`            | Requeue a library for transcoding or health checking.             |
| `set_staged_verdict` †     | Accept or reject an item staged for approval.                     |
| `bulk_update_files`        | Merge field updates into specific file records.                   |
| `delete_file` †            | Delete one file from disk and the database.                       |
| `bulk_delete_files` †      | Delete several files from disk and the database.                  |
| `delete_unhealthy_files` † | Delete everything in the transcode-error or health-error table.   |
| `delete_cache_file` †      | Remove leftover output from an interrupted worker.                |
| `find_duplicates`          | Start duplicate detection by metadata or sha256.                  |
| `stop_find_duplicates`     | Stop a running duplicate pass.                                    |

**Plugins** (12)

| Tool                               | Description                                            |
| ---------------------------------- | ------------------------------------------------------ |
| `search_plugins`                   | Search classic plugins (Community and Local).          |
| `search_flow_plugins`              | Search the nodes available inside a flow.              |
| `search_flow_templates`            | Search ready-made flow templates.                      |
| `read_plugin`                      | Read a classic plugin's source.                        |
| `save_plugin` †                    | Overwrite a local plugin's source.                     |
| `create_plugin` †                  | Create a basic local plugin with the plugin creator.   |
| `copy_community_plugin_to_local` † | Copy a Community plugin so it survives plugin updates. |
| `verify_plugin`                    | Check a plugin exists before wiring it into a library. |
| `delete_plugin` †                  | Delete a plugin from the server.                       |
| `update_community_plugins` †       | Pull the latest Community plugins.                     |
| `sync_plugins_to_nodes` †          | Push the server's plugins out to every node.           |
| `list_plugin_repo_versions`        | Recent commits on the upstream plugin repo.            |

**Flows** (2)

| Tool         | Description                                                        |
| ------------ | ------------------------------------------------------------------ |
| `list_flows` | Flows with ID, name, description and graph size.                   |
| `get_flow`   | One flow's complete graph — every node, its inputs, and the edges. |

**Statistics** (6)

| Tool                         | Description                                                     |
| ---------------------------- | --------------------------------------------------------------- |
| `get_pie_stats`              | Dashboard breakdowns by status, codec, container, resolution.   |
| `get_stream_stats`           | Codecs, languages and stream types across a library.            |
| `get_space_saved`            | Space saved over time, by library, node, worker type or plugin. |
| `get_worker_verdict_history` | Success, error and not-required counts over time.               |
| `get_resource_history`       | Server CPU, memory and heap over time.                          |
| `get_worker_history`         | Running worker counts by type over time.                        |

**Job reports** (6)

| Tool                    | Description                                                         |
| ----------------------- | ------------------------------------------------------------------- |
| `search_job_reports`    | Find job reports by filename.                                       |
| `get_job_report`        | Full worker log for a job — the ffmpeg command line and its errors. |
| `list_file_job_reports` | Every report recorded for one file, by `footprintId`.               |
| `read_job_report_file`  | Read an individual report file belonging to a job.                  |
| `delete_job_report` †   | Delete one report.                                                  |
| `delete_job_reports` †  | Delete reports in bulk, optionally filtered.                        |

**Backups** (5)

| Tool                  | Description                       |
| --------------------- | --------------------------------- |
| `list_backups`        | Backups with name, size and date. |
| `create_backup`       | Back up the Tdarr database.       |
| `get_backup_status`   | Progress of a backup in flight.   |
| `reset_backup_status` | Clear a stuck backup status.      |
| `delete_backup` †     | Delete a backup.                  |

**Automations** (3)

| Tool               | Description                                            |
| ------------------ | ------------------------------------------------------ |
| `list_automations` | Automation configurations on the server.               |
| `get_automation`   | One automation's trigger, payload shape and targets.   |
| `run_automation`   | Trigger an automation, optionally scoped and bypassed. |

**Database** (1)

| Tool             | Description                                                      |
| ---------------- | ---------------------------------------------------------------- |
| `query_database` | Read-only access to collections the dedicated tools don't cover. |

## Scope and safety

- **User accounts and API keys are out of scope.** There are no tools for registering users,
  resetting passwords or reading the users and API-key collections — `query_database` cannot reach
  them either.
- **Node↔server protocol endpoints are out of scope.** Task dispatch, worker relay and plugin
  download are how Tdarr's own nodes talk to the server; exposing them to an agent only corrupts
  farm state.
- **Flows are read-only.** An agent can read and explain any flow, but flow graphs are edited in
  the Tdarr flow editor.
- **Destructive tools are opt-in.** Anything that deletes data, interrupts work, writes plugin code
  or runs a command on the server is only registered with `TDARR_ALLOW_DESTRUCTIVE=true` — see
  [Destructive tools](#destructive-tools). Their descriptions still say what they destroy; confirm
  before letting an agent run them unattended.
- **Ordinary writes stay available.** Scans, requeues, schedule and plugin-stack changes, worker
  limits, node settings, `bulk_update_files`, backups and `run_automation` change server state but
  can be undone, so they are not gated.
- **Secrets stay in the environment.** The API key is read from env and sent only as the
  `x-api-key` header, and the client refuses to follow redirects so the key cannot be forwarded to
  another origin.

## Development

```bash
cargo build --release                        # target/release/tdarr-mcp
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
scripts/check-npm-package.sh                 # needs binaries/linux-x64/tdarr-mcp
scripts/check-api.sh                         # tool requests vs. the pinned Tdarr API spec
```

`tdarr-openapi.json` in the repo root is the Tdarr OpenAPI spec this server is built against, pinned
to the Tdarr release in `tdarr-openapi.version`; a live copy is available from your own instance
under **Tools → API Docs**. A weekly workflow opens an `api-drift` issue when Tdarr ships a new
release or the API changes; see `CLAUDE.md` for the details.

### Releasing

Run Actions > Publish > Run workflow with the version (or `gh workflow run publish.yml -f version=X.Y.Z`).
It builds, publishes to npm, creates the tag and GitHub release, and smoke-tests the published
package; `dry_run` stops before publishing. The version committed in `Cargo.toml` and `package.json`
is a `0.0.0` placeholder, stamped at build time by `scripts/set-version.sh`.

## License

MIT — see [LICENSE](./LICENSE).
