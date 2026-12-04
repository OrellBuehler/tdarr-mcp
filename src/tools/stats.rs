use crate::prelude::*;

fn scope_arg() -> S {
    string()
        .optional()
        .describe("Library ID to scope the stats to (default: all libraries)")
}

pub fn register(r: &mut Registry) {
    r.tool(
        "get_pie_stats",
        "Get the pie-chart statistics shown on the Tdarr dashboard (POST /api/v2/stats/get-pies) — file counts by transcode status, health status, container, video and audio codec, resolution and channel layout. Omit library_id for totals across every library.",
        object(vec![("library_id", scope_arg())]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/stats/get-pies", object_of(vec![("libraryId", a.value("library_id"))])).await
        },
    );

    r.tool(
        "get_stream_stats",
        "Get stream-level statistics (POST /api/v2/stats/get-streams) — the codecs, languages and stream types present across the library's files.",
        object(vec![("library_id", scope_arg())]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/stats/get-streams", object_of(vec![("libraryId", a.value("library_id"))])).await
        },
    );

    r.tool(
        "get_space_saved",
        "Get space saved by transcoding over time, bucketed (POST /api/v2/stats/get-space-saved). Filter by library, node, worker type or plugin to see which of them actually saves storage.",
        object(vec![
            ("timeframe", timeframe_arg()),
            ("library_id", string().optional().describe("Restrict to one library")),
            ("node_id", string().optional().describe("Restrict to one node")),
            ("worker_type", string().optional().describe("Restrict to one worker type, e.g. 'transcodecpu'")),
            ("plugin_id", string().optional().describe("Restrict to one plugin")),
        ]),
        Ann::Read,
        |c, a| async move {
            let data = object_of(vec![
                ("timeframe", a.value("timeframe")),
                ("libraryId", a.value("library_id")),
                ("nodeId", a.value("node_id")),
                ("workerType", a.value("worker_type")),
                ("pluginId", a.value("plugin_id")),
            ]);
            post_data(&c, "/api/v2/stats/get-space-saved", data).await
        },
    );

    r.tool(
        "get_worker_verdict_history",
        "Get transcode and health check outcomes over time, bucketed (POST /api/v2/stats/get-worker-verdict-hist) — successes, errors and not-required counts. The quickest way to see whether a change made failures go up.",
        object(vec![
            ("timeframe", timeframe_arg()),
            ("library_id", string().optional().describe("Restrict to one library")),
            ("node_id", string().optional().describe("Restrict to one node")),
            ("worker_type", string().optional().describe("Restrict to one worker type, e.g. 'transcodegpu'")),
        ]),
        Ann::Read,
        |c, a| async move {
            let data = object_of(vec![
                ("timeframe", a.value("timeframe")),
                ("libraryId", a.value("library_id")),
                ("nodeId", a.value("node_id")),
                ("workerType", a.value("worker_type")),
            ]);
            post_data(&c, "/api/v2/stats/get-worker-verdict-hist", data).await
        },
    );

    r.tool(
        "get_resource_history",
        "Get the Tdarr Server resource history (POST /api/v2/stats/get-res-hist) — CPU percentage, memory and heap usage over time.",
        object(vec![("timeframe", timeframe_arg())]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/stats/get-res-hist", object_of(vec![("timeframe", a.value("timeframe"))])).await
        },
    );

    r.tool(
        "get_worker_history",
        "Get the history of running worker counts by type (POST /api/v2/stats/get-running-worker-hist). Use it to check whether workers were actually busy over a period, or idle waiting for work.",
        object(vec![("timeframe", timeframe_arg())]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/stats/get-running-worker-hist", object_of(vec![("timeframe", a.value("timeframe"))])).await
        },
    );
}
