use crate::prelude::*;
use crate::tdarr::client::CrudRequest;

pub const COLLECTIONS: [&str; 12] = [
    "SettingsGlobalJSONDB",
    "LibrarySettingsJSONDB",
    "NodeJSONDB",
    "StatisticsJSONDB",
    "VariablesJSONDB",
    "FlowsJSONDB",
    "StagedJSONDB",
    "FileJSONDB",
    "F2FOutputJSONDB",
    "WorkerVerdictHistoryJSONDB",
    "JobsJSONDB",
    "AutomationsJSONDB",
];

pub fn register(r: &mut Registry) {
    r.tool(
        "query_database",
        "Read a Tdarr database collection directly (POST /api/v2/cruddb) for anything the dedicated tools do not cover — global settings, variables, staged items, jobs, statistics. Read-only: this tool cannot insert, update or remove documents. 'getAll' on FileJSONDB returns the entire file database, so prefer search_files there.",
        object(vec![
            ("collection", string_enum(&COLLECTIONS).describe("Collection to read")),
            ("mode", string_enum(&["getAll", "getById", "getByIndex"]).describe("getAll returns every document; getById and getByIndex look one up by doc_id")),
            ("doc_id", string().optional().describe("Document ID, required for getById and getByIndex")),
        ]),
        Ann::Read,
        |c, a| async move {
            let mode = a.req("mode");
            if mode != "getAll" && a.get("doc_id").is_none() {
                return Err(Error::text(format!("mode '{mode}' requires 'doc_id'")));
            }
            c.client
                .cruddb(CrudRequest { collection: a.req("collection"), mode, doc_id: a.str("doc_id") })
                .await
        },
    );
}
