use crate::prelude::*;

pub fn register(r: &mut Registry) {
    let allow = r.ctx.allow_destructive;

    r.tool(
        "get_status",
        "Get Tdarr Server status: version, build date, uptime, OS and server engine (GET /api/v2/status). Also serves as a connectivity/API-key check — call this first when something looks wrong.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { c.client.get("/api/v2/status").await },
    );

    r.tool(
        "get_server_time",
        "Get the current time on the Tdarr Server as a Unix epoch in milliseconds. Useful for interpreting the epoch timestamps returned by file and job records.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-time-now").await },
    );

    r.tool(
        "get_server_log",
        "Get the Tdarr Server log as plain text (GET /api/v2/get-server-log). Returns the trailing lines only (default 100) — the full log can be very large.",
        object(vec![("lines", lines_arg())]),
        Ann::Read,
        |c, a| async move {
            let text = c.client.fetch_text("/api/v2/get-server-log").await?;
            Ok(Value::String(tail(&text, a.i64("lines"))))
        },
    );

    r.tool(
        "get_resource_stats",
        "Get current Tdarr Server resource usage: process uptime and heap, plus host CPU percentage and memory used/total (POST /api/v2/get-res-stats).",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-res-stats").await },
    );

    r.tool(
        "get_db_statuses",
        "Get the status of the Tdarr databases (POST /api/v2/get-db-statuses). Use when the UI reports the database as loading, busy or corrupted.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-db-statuses").await },
    );

    r.tool(
        "get_process_info",
        "Get the process tree of the server and every connected node — pid, ppid, executable, script and memory usage per process (POST /api/v2/get-process-info). Useful for spotting stuck ffmpeg/HandBrake child processes.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-process-info").await },
    );

    r.tool(
        "get_performance_stats",
        "Get Tdarr internal performance statistics (POST /api/v2/performance-stats) — timings for server operations, used to diagnose a slow server or database.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/performance-stats").await },
    );

    r.tool(
        "check_for_update",
        if allow {
            "Check whether a Tdarr update is available (POST /api/v2/updater/check). Defaults to a check only. Set download_update to fetch the update, and apply_update to install it — applying an update requires calling relaunch_server afterwards."
        } else {
            "Check whether a Tdarr update is available (POST /api/v2/updater/check). Check only: download_update and apply_update are rejected unless the server is started with TDARR_ALLOW_DESTRUCTIVE=true."
        },
        object(vec![
            ("download_update", boolean().optional().describe("Download the new version if one is available (default false)")),
            ("apply_update", boolean().optional().describe("Apply a downloaded update (default false). Requires a relaunch afterwards.")),
            ("reset_updater", boolean().optional().describe("Reset a stuck updater state before checking (default false)")),
        ]),
        if allow { Ann::Destructive } else { Ann::Write },
        move |c, a| async move {
            let download = a.bool("download_update").unwrap_or(false);
            let apply = a.bool("apply_update").unwrap_or(false);
            if !allow && (download || apply) {
                return Err(Error::text("download_update and apply_update require TDARR_ALLOW_DESTRUCTIVE=true; without it check_for_update only checks."));
            }
            c.client
                .post(
                    "/api/v2/updater/check",
                    Some(json!({
                        "downloadUpdate": download,
                        "applyUpdate": apply,
                        "resetUpdater": a.bool("reset_updater").unwrap_or(false),
                    })),
                )
                .await
        },
    );

    r.tool(
        "get_package_index",
        "Get the Tdarr package index (POST /api/v2/updater/package-index) — the versions and artifacts the updater can install.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/updater/package-index").await },
    );

    if !allow {
        return;
    }

    r.tool(
        "relaunch_server",
        "Relaunch Tdarr Server to finish applying a downloaded update (POST /api/v2/updater/relaunch). Only call this after check_for_update reported the update as applied — it interrupts running jobs.",
        object(vec![]),
        Ann::Destructive,
        |c, _| async move { post_empty(&c, "/api/v2/updater/relaunch").await },
    );

    r.tool(
        "restart_server",
        "Restart Tdarr Server (POST /api/v2/restart-server). Disruptive: running workers are interrupted and every node reconnects. Ask the user before calling this.",
        object(vec![]),
        Ann::Destructive,
        |c, _| async move { post_empty(&c, "/api/v2/restart-server").await },
    );

    r.tool(
        "restart_ui",
        "Restart the Tdarr web UI process (GET /api/v2/restart-ui). Does not interrupt transcoding — use it when the UI is unresponsive but jobs are fine.",
        object(vec![]),
        Ann::Destructive,
        |c, _| async move { c.client.get("/api/v2/restart-ui").await },
    );

    r.tool(
        "run_help_command",
        "Run an ffmpeg or HandBrake help command on the server and return its output (POST /api/v2/run-help-command). Use it to check which encoders, filters or presets the server's binaries actually support before writing transcode arguments.",
        object(vec![
            ("mode", string().describe("Which binary to query, e.g. 'ffmpeg' or 'handbrake'")),
            ("text", string().describe("Arguments to pass, e.g. '-encoders', '-hwaccels' or '-h encoder=hevc_nvenc'")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/run-help-command", json!({"mode": a.req("mode"), "text": a.req("text")})).await
        },
    );
}
