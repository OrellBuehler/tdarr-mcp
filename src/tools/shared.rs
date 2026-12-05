use crate::prelude::*;

pub fn library_arg() -> S {
    string().describe("Library ID (dbID), from list_libraries")
}

pub fn node_arg() -> S {
    string().describe("Node ID, from list_nodes")
}

pub fn timeframe_arg() -> S {
    string()
        .optional()
        .describe("Timeframe to report over, as used by the Tdarr UI")
}

pub fn lines_arg() -> S {
    int()
        .min(0)
        .optional()
        .describe("Number of trailing lines to return (default 100; use 0 for the full log)")
}

pub fn filter_list() -> S {
    array(object(vec![("id", string()), ("value", string())]))
}

pub async fn post_data(c: &Ctx, path: &str, data: Value) -> Result<Value> {
    c.client.post(path, Some(json!({ "data": data }))).await
}

pub async fn post_empty(c: &Ctx, path: &str) -> Result<Value> {
    c.client.post(path, None).await
}
