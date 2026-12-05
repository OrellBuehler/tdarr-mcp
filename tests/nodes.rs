mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::nodes::register;

#[tokio::test]
async fn list_nodes_summarizes_each_node_by_id() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"n1": {
        "_id": "n1",
        "nodeName": "basement",
        "nodePaused": false,
        "workers": {"w1": {}},
        "workerLimits": {"transcodecpu": 2},
        "config": {"secret": "hidden"}
    }}))])
    .await;
    let res = e.call("list_nodes", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/get-nodes");
    assert_eq!(
        parsed(&res),
        json!({"n1": {
            "_id": "n1",
            "nodeName": "basement",
            "nodePaused": false,
            "workerLimits": {"transcodecpu": 2},
            "runningWorkers": 1
        }})
    );
}

#[tokio::test]
async fn list_nodes_returns_the_raw_records_when_detailed() {
    let e = default_env(register).await;
    let raw = json!({"n1": {"_id": "n1", "workers": {}, "config": {"a": 1}}});
    e.script(vec![json_reply(raw.clone())]).await;
    let res = e.call("list_nodes", json!({"detailed": true})).await;
    assert_eq!(parsed(&res), raw);
}

#[tokio::test]
async fn get_node_log_tails_a_text_log() {
    let e = default_env(register).await;
    e.script(vec![text_reply("a\nb\nc")]).await;
    let res = e
        .call("get_node_log", json!({"node_id": "n1", "lines": 2}))
        .await;
    assert_eq!(e.body(0).await, json!({"data": {"nodeID": "n1"}}));
    assert_eq!(res.text, "b\nc");
}

#[tokio::test]
async fn get_node_log_passes_a_json_log_through_untouched() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"log": "a\nb\nc"}))]).await;
    let res = e
        .call("get_node_log", json!({"node_id": "n1", "lines": 1}))
        .await;
    assert_eq!(parsed(&res), json!({"log": "a\nb\nc"}));
}

#[tokio::test]
async fn get_dispatch_readiness_passes_number_of_nodes_as_a_query_param() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"ready": true, "reasons": []}))])
        .await;
    e.call("get_dispatch_readiness", json!({"number_of_nodes": 2}))
        .await;
    assert_eq!(e.url(0).await, "/api/v2/nodes/ready?numberOfNodes=2");
}

#[tokio::test]
async fn get_dispatch_readiness_omits_the_query_string_when_unset() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"ready": true}))]).await;
    e.call("get_dispatch_readiness", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/nodes/ready");
}

#[tokio::test]
async fn update_node_forwards_the_update_object_untouched() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "update_node",
        json!({"node_id": "n1", "node_updates": {"nodePaused": true}}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/update-node");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"nodeID": "n1", "nodeUpdates": {"nodePaused": true}}})
    );
}

#[tokio::test]
async fn alter_worker_limit_maps_its_arguments_to_the_api_field_names() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "alter_worker_limit",
        json!({"node_id": "n1", "process": "increase", "worker_type": "transcodegpu"}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"nodeID": "n1", "process": "increase", "workerType": "transcodegpu"}})
    );
}

#[tokio::test]
async fn cancel_worker_item_and_kill_worker_hit_their_own_endpoints() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call(
        "cancel_worker_item",
        json!({"node_id": "n1", "worker_id": "w1", "cause": "stuck"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/cancel-worker-item");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"nodeID": "n1", "workerID": "w1", "cause": "stuck"}})
    );
    e.call("kill_worker", json!({"node_id": "n1", "worker_id": "w1"}))
        .await;
    assert_eq!(e.url(1).await, "/api/v2/kill-worker");
    assert_eq!(
        e.body(1).await,
        json!({"data": {"nodeID": "n1", "workerID": "w1"}})
    );
}

#[tokio::test]
async fn restart_node_and_disconnect_node_send_only_the_node_id() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call("restart_node", json!({"node_id": "n1"})).await;
    assert_eq!(e.url(0).await, "/api/v2/restart-node");
    e.call("disconnect_node", json!({"node_id": "n1"})).await;
    assert_eq!(e.url(1).await, "/api/v2/disconnect-node");
    assert_eq!(e.body(1).await, json!({"data": {"nodeID": "n1"}}));
}
