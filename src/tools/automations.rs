use crate::prelude::*;
use crate::tdarr::client::CrudRequest;

const AUTOMATIONS: &str = "AutomationsJSONDB";

pub fn register(r: &mut Registry) {
    r.tool(
        "list_automations",
        "List the automation configurations defined on the server. The _id of one of these is the config_id run_automation takes.",
        object(vec![]),
        Ann::Read,
        |c, _| async move {
            c.client.cruddb(CrudRequest { collection: AUTOMATIONS, mode: "getAll", doc_id: None }).await
        },
    );

    r.tool(
        "get_automation",
        "Get one automation configuration in full — its trigger, payload shape and targets.",
        object(vec![(
            "config_id",
            string().describe("Automation config ID, from list_automations"),
        )]),
        Ann::Read,
        |c, a| async move {
            c.client
                .cruddb(CrudRequest {
                    collection: AUTOMATIONS,
                    mode: "getById",
                    doc_id: Some(a.req("config_id")),
                })
                .await
        },
    );

    r.tool(
        "run_automation",
        "Manually trigger an automation (POST /api/v2/run-automation). Scope it to specific libraries or nodes, and use the bypass flags only when you deliberately want to jump the worker or staged-file limits.",
        object(vec![
            ("config_id", string().describe("Automation config ID, from list_automations")),
            ("payload", record().optional().describe("Payload passed to the automation, shaped by that automation's config")),
            ("library_ids", array(string()).optional().describe("Restrict the run to these libraries")),
            ("target_node_ids", array(string()).optional().describe("Restrict the run to these node IDs")),
            ("target_node_names", array(string()).optional().describe("Restrict the run to these node names")),
            ("execute_immediately", boolean().optional().describe("Run now instead of queueing behind existing work")),
            ("bypass_worker_limits", boolean().optional().describe("Ignore the nodes' configured worker limits")),
            ("bypass_staged_file_limit", boolean().optional().describe("Ignore the staged file limit")),
        ]),
        Ann::Write,
        |c, a| async move {
            let data = object_of(vec![
                ("configId", a.value("config_id")),
                ("payload", a.value("payload")),
                ("libraryIds", a.value("library_ids")),
                ("targetNodeIds", a.value("target_node_ids")),
                ("targetNodeNames", a.value("target_node_names")),
                ("executeImmediately", a.value("execute_immediately")),
                ("bypassWorkerLimits", a.value("bypass_worker_limits")),
                ("bypassStagedFileLimit", a.value("bypass_staged_file_limit")),
            ]);
            post_data(&c, "/api/v2/run-automation", data).await
        },
    );
}
