use crate::prelude::*;

pub fn register(r: &mut Registry) {
    r.tool(
        "list_nodes",
        "List the connected Tdarr nodes (GET /api/v2/get-nodes), keyed by node ID. The summary gives name, paused state, version, worker limits, running worker count and resource stats; pass detailed for the full record including every running worker.",
        object(vec![("detailed", boolean().optional().describe("Return the full node records instead of the summary"))]),
        Ann::Read,
        |c, a| async move {
            let res = c.client.get("/api/v2/get-nodes").await?;
            summarize_nodes(&res, a.bool("detailed").unwrap_or(false))
        },
    );

    r.tool(
        "get_node_log",
        "Get a node's log as plain text (POST /api/v2/get-node-log). Returns the trailing lines only (default 100). Use it to see why a node's transcodes are failing.",
        object(vec![("node_id", node_arg()), ("lines", lines_arg())]),
        Ann::Read,
        |c, a| async move {
            let res = post_data(&c, "/api/v2/get-node-log", json!({"nodeID": a.req("node_id")})).await?;
            Ok(match res {
                Value::String(text) => Value::String(tail(&text, a.i64("lines"))),
                other => other,
            })
        },
    );

    r.tool(
        "get_dispatch_readiness",
        "Check whether the server is ready to dispatch tasks and has finished server/node plugin setup (GET /api/v2/nodes/ready). Returns { ready, reasons } — call it before queueing work after a restart.",
        object(vec![("number_of_nodes", int().min(0).optional().describe("Require at least this many connected nodes before reporting ready"))]),
        Ann::Read,
        |c, a| async move {
            let qs = match a.i64("number_of_nodes") {
                Some(n) => format!("?numberOfNodes={n}"),
                None => String::new(),
            };
            c.client.get(&format!("/api/v2/nodes/ready{qs}")).await
        },
    );

    r.tool(
        "update_node",
        "Update a connected node's settings (POST /api/v2/update-node). node_updates is merged into the node record — e.g. { nodePaused: true } to pause a node, { nodeName: 'basement' } to rename it, or { priority: 1 } to change its task priority. Read the current record with list_nodes(detailed) first.",
        object(vec![
            ("node_id", node_arg()),
            ("node_updates", record().describe("Object of node fields to change, e.g. { nodePaused: true }")),
        ]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(&c, "/api/v2/update-node", json!({"nodeID": a.req("node_id"), "nodeUpdates": a.value("node_updates")})).await
        },
    );

    r.tool(
        "alter_worker_limit",
        "Increase or decrease by one the number of workers of a given type on a node (POST /api/v2/alter-worker-limit). Call it repeatedly to move the limit by more than one.",
        object(vec![
            ("node_id", node_arg()),
            ("process", string_enum(&["increase", "decrease"]).describe("Direction to move the limit")),
            ("worker_type", string_enum(&["healthcheckcpu", "healthcheckgpu", "transcodecpu", "transcodegpu"]).describe("Which worker pool to change")),
        ]),
        Ann::Write,
        |c, a| async move {
            post_data(&c, "/api/v2/alter-worker-limit", json!({"nodeID": a.req("node_id"), "process": a.req("process"), "workerType": a.req("worker_type")})).await
        },
    );

    r.tool(
        "cancel_worker_item",
        "Cancel the item a worker is currently processing (POST /api/v2/cancel-worker-item). The worker stays alive and picks up the next item; the cancelled file goes back to the queue.",
        object(vec![
            ("node_id", node_arg()),
            ("worker_id", string().describe("Worker ID, from the node's workers in list_nodes(detailed)")),
            ("cause", string().describe("Reason recorded against the cancellation")),
        ]),
        Ann::Write,
        |c, a| async move {
            post_data(&c, "/api/v2/cancel-worker-item", json!({"nodeID": a.req("node_id"), "workerID": a.req("worker_id"), "cause": a.req("cause")})).await
        },
    );

    if !r.ctx.allow_destructive {
        return;
    }

    r.tool(
        "kill_worker",
        "Kill a worker on a node (POST /api/v2/kill-worker). Unlike cancel_worker_item this removes the worker itself — use it for a worker that is wedged and not responding to a cancel.",
        object(vec![
            ("node_id", node_arg()),
            ("worker_id", string().describe("Worker ID, from the node's workers in list_nodes(detailed)")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/kill-worker", json!({"nodeID": a.req("node_id"), "workerID": a.req("worker_id")})).await
        },
    );

    r.tool(
        "restart_node",
        "Restart a node process (POST /api/v2/restart-node). Its running workers are interrupted and their files are requeued.",
        object(vec![("node_id", node_arg())]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/restart-node", json!({"nodeID": a.req("node_id")})).await },
    );

    r.tool(
        "disconnect_node",
        "Forcefully disconnect a node from the server (POST /api/v2/disconnect-node). Use it to clear a node that shows as connected but is actually gone.",
        object(vec![("node_id", node_arg())]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/disconnect-node", json!({"nodeID": a.req("node_id")})).await },
    );
}
