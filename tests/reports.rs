mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::{automations, backups, db, reports, stats};

#[tokio::test]
async fn get_job_report_encodes_the_job_id_into_the_path() {
    let e = default_env(reports::register).await;
    e.script(vec![json_reply(json!({"jobId": "a b", "text": "log"}))])
        .await;
    e.call("get_job_report", json!({"job_id": "a b"})).await;
    assert_eq!(e.url(0).await, "/api/v2/job-reports/a%20b");
    assert_eq!(e.method(0).await, "GET");
}

#[tokio::test]
async fn search_job_reports_sends_search_terms() {
    let e = default_env(reports::register).await;
    e.script(vec![json_reply(json!({"jobReports": []}))]).await;
    e.call("search_job_reports", json!({"search": "failed"}))
        .await;
    assert_eq!(e.body(0).await, json!({"data": {"searchTerms": "failed"}}));
}

#[tokio::test]
async fn list_file_job_reports_and_read_job_report_file_use_the_footprint_id() {
    let e = default_env(reports::register).await;
    e.script(vec![json_reply(json!([])), json_reply(json!({"text": ""}))])
        .await;
    e.call("list_file_job_reports", json!({"footprint_id": "fp1"}))
        .await;
    assert_eq!(e.body(0).await, json!({"data": {"footprintId": "fp1"}}));
    e.call(
        "read_job_report_file",
        json!({"footprint_id": "fp1", "job_id": "j1", "job_file_id": "jf1"}),
    )
    .await;
    assert_eq!(
        e.body(1).await,
        json!({"data": {"footprintId": "fp1", "jobId": "j1", "jobFileId": "jf1"}})
    );
}

#[tokio::test]
async fn delete_job_reports_defaults_to_an_empty_filter_list() {
    let e = default_env(reports::register).await;
    e.script(vec![json_reply(json!({"success": true}))]).await;
    e.call("delete_job_reports", json!({})).await;
    assert_eq!(e.body(0).await, json!({"data": {"filters": []}}));
}

#[tokio::test]
async fn backup_tools_post_to_their_endpoints() {
    let e = default_env(backups::register).await;
    e.script(vec![
        json_reply(json!([])),
        json_reply(json!(true)),
        text_reply("ok"),
    ])
    .await;
    e.call("list_backups", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/get-backups");
    e.call("create_backup", json!({})).await;
    assert_eq!(e.url(1).await, "/api/v2/create-backup");
    e.call("delete_backup", json!({"name": "backup-1.zip"}))
        .await;
    assert_eq!(e.body(2).await, json!({"data": {"name": "backup-1.zip"}}));
}

#[tokio::test]
async fn run_automation_sends_only_the_fields_that_were_provided() {
    let e = default_env(automations::register).await;
    e.script(vec![json_reply(json!({"success": true}))]).await;
    e.call("run_automation", json!({"config_id": "a1"})).await;
    assert_eq!(e.body(0).await, json!({"data": {"configId": "a1"}}));
}

#[tokio::test]
async fn run_automation_maps_its_optional_arguments_to_the_api_names() {
    let e = default_env(automations::register).await;
    e.script(vec![json_reply(json!({"success": true}))]).await;
    e.call(
        "run_automation",
        json!({
            "config_id": "a1",
            "payload": {"x": 1},
            "library_ids": ["lib1"],
            "target_node_ids": ["n1"],
            "execute_immediately": true,
            "bypass_worker_limits": false
        }),
    )
    .await;
    assert_eq!(
        e.body(0).await["data"],
        json!({
            "configId": "a1",
            "payload": {"x": 1},
            "libraryIds": ["lib1"],
            "targetNodeIds": ["n1"],
            "executeImmediately": true,
            "bypassWorkerLimits": false
        })
    );
}

#[tokio::test]
async fn list_automations_reads_the_automation_collection() {
    let e = default_env(automations::register).await;
    e.script(vec![json_reply(json!([]))]).await;
    e.call("list_automations", json!({})).await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"collection": "AutomationsJSONDB", "mode": "getAll"}})
    );
}

#[tokio::test]
async fn stats_tools_scope_by_library_and_timeframe() {
    let e = default_env(stats::register).await;
    e.script(vec![
        json_reply(json!({"pieStats": {}})),
        json_reply(json!({"buckets": []})),
    ])
    .await;
    e.call("get_pie_stats", json!({"library_id": "lib1"})).await;
    assert_eq!(e.url(0).await, "/api/v2/stats/get-pies");
    assert_eq!(e.body(0).await, json!({"data": {"libraryId": "lib1"}}));
    e.call(
        "get_space_saved",
        json!({"timeframe": "Last30Days", "node_id": "n1"}),
    )
    .await;
    assert_eq!(
        e.body(1).await["data"],
        json!({"timeframe": "Last30Days", "nodeId": "n1"})
    );
}

#[tokio::test]
async fn stats_tools_send_an_empty_data_object_when_unscoped() {
    let e = default_env(stats::register).await;
    e.script(vec![json_reply(json!({}))]).await;
    e.call("get_pie_stats", json!({})).await;
    assert_eq!(e.body(0).await, json!({"data": {}}));
}

#[tokio::test]
async fn query_database_refuses_get_by_id_without_a_doc_id() {
    let e = default_env(db::register).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "query_database",
            json!({"collection": "FileJSONDB", "mode": "getById"}),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(res.text, "mode 'getById' requires 'doc_id'");
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn query_database_passes_read_modes_through_to_cruddb() {
    let e = default_env(db::register).await;
    e.script(vec![json_reply(json!({}))]).await;
    e.call(
        "query_database",
        json!({"collection": "SettingsGlobalJSONDB", "mode": "getAll"}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"collection": "SettingsGlobalJSONDB", "mode": "getAll"}})
    );
}

#[tokio::test]
async fn query_database_cannot_reach_the_user_and_api_key_collections_or_write_modes() {
    let e = default_env(db::register).await;
    e.script(vec![]).await;
    for args in [
        json!({"collection": "UsersJSONDB", "mode": "getAll"}),
        json!({"collection": "ApiKeysJSONDB", "mode": "getAll"}),
        json!({"collection": "NodeJSONDB", "mode": "removeAll"}),
    ] {
        let res = e.call("query_database", args).await;
        assert!(res.is_error);
        assert!(res
            .text
            .starts_with("MCP error -32602: Input validation error"));
    }
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn delete_job_report_sends_the_job_id() {
    let e = default_env(reports::register).await;
    e.script(vec![json_reply(json!({}))]).await;
    e.call("delete_job_report", json!({"job_id": "j1"})).await;
    assert_eq!(e.url(0).await, "/api/v2/delete-job-report");
    assert_eq!(e.body(0).await, json!({"data": {"jobId": "j1"}}));
}

#[tokio::test]
async fn backup_status_tools_post_without_a_body() {
    for (tool, path) in [
        ("get_backup_status", "/api/v2/get-backup-status"),
        ("reset_backup_status", "/api/v2/reset-backup-status"),
    ] {
        let e = default_env(backups::register).await;
        e.script(vec![json_reply(json!({}))]).await;
        e.call(tool, json!({})).await;
        assert_eq!(e.url(0).await, path, "{tool}");
        assert_eq!(e.method(0).await, "POST", "{tool}");
    }
}

#[tokio::test]
async fn get_automation_reads_one_config_through_cruddb() {
    let e = default_env(automations::register).await;
    e.script(vec![json_reply(json!({"_id": "a1"}))]).await;
    e.call("get_automation", json!({"config_id": "a1"})).await;
    assert_eq!(e.url(0).await, "/api/v2/cruddb");
    let body = e.body(0).await;
    assert_eq!(body["data"]["mode"], "getById");
    assert_eq!(body["data"]["docID"], "a1");
}

#[tokio::test]
async fn stats_tools_pass_their_filters_in_data() {
    let e = default_env(stats::register).await;
    e.script(vec![
        json_reply(json!({})),
        json_reply(json!({})),
        json_reply(json!({})),
        json_reply(json!({})),
    ])
    .await;
    e.call("get_resource_history", json!({"timeframe": "1h"}))
        .await;
    e.call("get_stream_stats", json!({"library_id": "lib1"}))
        .await;
    e.call("get_worker_history", json!({"timeframe": "1h"}))
        .await;
    e.call(
        "get_worker_verdict_history",
        json!({"timeframe": "1h", "library_id": "lib1", "node_id": "n1", "worker_type": "transcodecpu"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/stats/get-res-hist");
    assert_eq!(e.body(0).await, json!({"data": {"timeframe": "1h"}}));
    assert_eq!(e.url(1).await, "/api/v2/stats/get-streams");
    assert_eq!(e.body(1).await, json!({"data": {"libraryId": "lib1"}}));
    assert_eq!(e.url(2).await, "/api/v2/stats/get-running-worker-hist");
    assert_eq!(e.body(2).await, json!({"data": {"timeframe": "1h"}}));
    assert_eq!(e.url(3).await, "/api/v2/stats/get-worker-verdict-hist");
    assert_eq!(
        e.body(3).await,
        json!({"data": {"timeframe": "1h", "libraryId": "lib1", "nodeId": "n1", "workerType": "transcodecpu"}})
    );
}
