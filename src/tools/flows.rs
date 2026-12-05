use crate::prelude::*;
use crate::tdarr::client::CrudRequest;

const FLOWS: &str = "FlowsJSONDB";

pub fn register(r: &mut Registry) {
    r.tool(
        "list_flows",
        "List the Tdarr flows defined on the server with their ID, name, description and size. A library's flowId (from list_libraries) points at one of these.",
        object(vec![("detailed", boolean().optional().describe("Return the full flow graphs instead of the summary"))]),
        Ann::Read,
        |c, a| async move {
            let res = c.client.cruddb(CrudRequest { collection: FLOWS, mode: "getAll", doc_id: None }).await?;
            summarize_list(&res, summarize_flow, a.bool("detailed").unwrap_or(false))
        },
    );

    r.tool(
        "get_flow",
        "Get one flow's complete graph — every node with its plugin ID and inputs, plus the edges between them. Read this to explain or debug what a library's flow actually does.",
        object(vec![("flow_id", string().describe("Flow ID, from list_flows"))]),
        Ann::Read,
        |c, a| async move {
            c.client.cruddb(CrudRequest { collection: FLOWS, mode: "getById", doc_id: Some(a.req("flow_id")) }).await
        },
    );
}
