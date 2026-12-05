mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::{flows, plugins};

#[tokio::test]
async fn search_plugins_sends_string_and_plugin_type() {
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!([[{"Name": "Tdarr_Plugin_x"}], ""]))])
        .await;
    e.call(
        "search_plugins",
        json!({"search": "hevc", "plugin_type": "Video"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/search-plugins");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"string": "hevc", "pluginType": "Video"}})
    );
}

#[tokio::test]
async fn search_flow_plugins_and_search_flow_templates_use_their_own_endpoints() {
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!([])), json_reply(json!([]))])
        .await;
    e.call(
        "search_flow_plugins",
        json!({"search": "", "plugin_type": "any"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/search-flow-plugins");
    e.call(
        "search_flow_templates",
        json!({"search": "", "plugin_type": "any"}),
    )
    .await;
    assert_eq!(e.url(1).await, "/api/v2/search-flow-templates");
}

#[tokio::test]
async fn read_plugin_and_save_plugin_map_source_and_id() {
    let e = default_env(plugins::register).await;
    e.script(vec![
        json_reply(json!(["module.exports = {}", true])),
        json_reply(json!([true])),
    ])
    .await;
    e.call(
        "read_plugin",
        json!({"plugin_source": "Local", "plugin_id": "p"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/read-plugin-text");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"pluginSource": "Local", "pluginID": "p"}})
    );
    e.call(
        "save_plugin",
        json!({"plugin_source": "Local", "plugin_id": "p", "text": "code"}),
    )
    .await;
    assert_eq!(
        e.body(1).await,
        json!({"data": {"pluginSource": "Local", "pluginID": "p", "text": "code"}})
    );
}

#[tokio::test]
async fn create_plugin_builds_the_details_and_action_envelopes() {
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!(true))]).await;
    e.call(
        "create_plugin",
        json!({
            "name": "My Plugin",
            "type": "Video",
            "operation": "Transcode",
            "description": "does a thing",
            "conditionals": "file.video_codec_name === 'h264'",
            "preset": "-c:v hevc",
            "container": ".mkv",
            "handbrake_mode": false,
            "ffmpeg_mode": true,
            "process_file": true,
            "info_log": "transcoding"
        }),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {
            "details": {
                "Name": "My Plugin",
                "Type": "Video",
                "Operation": "Transcode",
                "Description": "does a thing"
            },
            "conditionalsString": "file.video_codec_name === 'h264'",
            "conditionalNotes": "",
            "action": {
                "preset": "-c:v hevc",
                "container": ".mkv",
                "handbrakeMode": false,
                "ffmpegMode": true,
                "processFile": true,
                "infoLog": "transcoding"
            }
        }})
    );
}

#[tokio::test]
async fn create_plugin_accepts_a_string_process_file_and_notes() {
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!(true))]).await;
    let res = e
        .call(
            "create_plugin",
            json!({
                "name": "n", "type": "t", "operation": "o", "description": "d",
                "conditionals": "c", "conditional_notes": "notes", "preset": "p",
                "container": ".mp4", "handbrake_mode": true, "ffmpeg_mode": false,
                "process_file": "true", "info_log": "i"
            }),
        )
        .await;
    assert!(!res.is_error);
    let body = e.body(0).await;
    assert_eq!(body["data"]["conditionalNotes"], "notes");
    assert_eq!(body["data"]["action"]["processFile"], "true");
}

#[tokio::test]
async fn create_plugin_rejects_a_process_file_that_is_neither_boolean_nor_string() {
    let e = default_env(plugins::register).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "create_plugin",
            json!({
                "name": "n", "type": "t", "operation": "o", "description": "d",
                "conditionals": "c", "preset": "p", "container": ".mp4",
                "handbrake_mode": true, "ffmpeg_mode": false, "process_file": 5, "info_log": "i"
            }),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(
        res.text,
        "MCP error -32602: Input validation error: Invalid arguments for tool create_plugin: Invalid input at process_file"
    );
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn copy_community_plugin_to_local_and_update_community_plugins_default_their_flags_to_false()
{
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!([true])), text_reply("ok")])
        .await;
    e.call("copy_community_plugin_to_local", json!({"plugin_id": "p"}))
        .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"pluginID": "p", "forceOverwrite": false}})
    );
    e.call("update_community_plugins", json!({})).await;
    assert_eq!(e.body(1).await, json!({"data": {"force": false}}));
}

#[tokio::test]
async fn verify_plugin_and_delete_plugin_send_their_own_field_names() {
    let e = default_env(plugins::register).await;
    e.script(vec![json_reply(json!(true)), json_reply(json!([true]))])
        .await;
    e.call(
        "verify_plugin",
        json!({"plugin_id": "p", "community": true}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"pluginID": "p", "community": true}})
    );
    e.call(
        "delete_plugin",
        json!({"plugin_source": "Local", "plugin_id": "p"}),
    )
    .await;
    assert_eq!(
        e.body(1).await,
        json!({"data": {"pluginSource": "Local", "pluginID": "p"}})
    );
}

#[tokio::test]
async fn sync_plugins_to_nodes_and_list_plugin_repo_versions_post_without_a_body() {
    let e = default_env(plugins::register).await;
    e.script(vec![text_reply("ok"), json_reply(json!({}))])
        .await;
    e.call("sync_plugins_to_nodes", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/sync-plugins");
    assert!(e.raw_body(0).await.is_empty());
    e.call("list_plugin_repo_versions", json!({})).await;
    assert_eq!(e.url(1).await, "/api/v2/plugin-repo-versions");
}

#[tokio::test]
async fn list_flows_summarizes_the_graph_size() {
    let e = default_env(flows::register).await;
    e.script(vec![json_reply(json!([{
        "_id": "f1",
        "name": "Remux",
        "description": "d",
        "flowPlugins": [1, 2, 3],
        "flowEdges": [1, 2]
    }]))])
    .await;
    let res = e.call("list_flows", json!({})).await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"collection": "FlowsJSONDB", "mode": "getAll"}})
    );
    assert_eq!(
        parsed(&res),
        json!([{"_id": "f1", "name": "Remux", "description": "d", "nodeCount": 3, "edgeCount": 2}])
    );
}

#[tokio::test]
async fn get_flow_returns_the_whole_graph() {
    let e = default_env(flows::register).await;
    let raw = json!({"_id": "f1", "flowPlugins": [{"pluginId": "x"}]});
    e.script(vec![json_reply(raw.clone())]).await;
    let res = e.call("get_flow", json!({"flow_id": "f1"})).await;
    assert_eq!(
        e.body(0).await["data"],
        json!({"collection": "FlowsJSONDB", "mode": "getById", "docID": "f1"})
    );
    assert_eq!(parsed(&res), raw);
}
