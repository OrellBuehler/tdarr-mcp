mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::system::register;

#[tokio::test]
async fn get_status_gets_the_status_endpoint() {
    let e = default_env(register).await;
    e.script(vec![json_reply(
        json!({"version": "2.45.01", "uptime": 42}),
    )])
    .await;
    let res = e.call("get_status", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/status");
    assert_eq!(e.method(0).await, "GET");
    assert_eq!(parsed(&res), json!({"version": "2.45.01", "uptime": 42}));
}

#[tokio::test]
async fn get_server_log_tails_the_log_to_the_requested_number_of_lines() {
    let e = default_env(register).await;
    let log: Vec<String> = (1..=10).map(|i| format!("line {i}")).collect();
    e.script(vec![text_reply(&log.join("\n"))]).await;
    let res = e.call("get_server_log", json!({"lines": 3})).await;
    assert_eq!(e.url(0).await, "/api/v2/get-server-log");
    assert_eq!(res.text, "line 8\nline 9\nline 10");
}

#[tokio::test]
async fn get_server_log_defaults_to_the_last_hundred_lines() {
    let e = default_env(register).await;
    let log: Vec<String> = (1..=150).map(|i| format!("line {i}")).collect();
    e.script(vec![text_reply(&log.join("\n"))]).await;
    let res = e.call("get_server_log", json!({})).await;
    assert_eq!(res.text.lines().count(), 100);
    assert!(res.text.starts_with("line 51\n"));
}

#[tokio::test]
async fn get_server_log_returns_everything_for_lines_0() {
    let e = default_env(register).await;
    e.script(vec![text_reply("a\nb")]).await;
    let res = e.call("get_server_log", json!({"lines": 0})).await;
    assert_eq!(res.text, "a\nb");
}

#[tokio::test]
async fn get_resource_stats_posts_to_get_res_stats() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"os": {"cpuPerc": "12"}}))])
        .await;
    e.call("get_resource_stats", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/get-res-stats");
    assert_eq!(e.method(0).await, "POST");
    assert!(e.raw_body(0).await.is_empty());
}

#[tokio::test]
async fn check_for_update_defaults_every_updater_flag_to_false() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"newVersionAvailable": false}))])
        .await;
    e.call("check_for_update", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/updater/check");
    assert_eq!(
        e.body(0).await,
        json!({"downloadUpdate": false, "applyUpdate": false, "resetUpdater": false})
    );
}

#[tokio::test]
async fn check_for_update_forwards_the_flags_it_is_given() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({}))]).await;
    e.call(
        "check_for_update",
        json!({"download_update": true, "apply_update": true}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"downloadUpdate": true, "applyUpdate": true, "resetUpdater": false})
    );
}

#[tokio::test]
async fn run_help_command_wraps_mode_and_text_in_a_data_envelope() {
    let e = default_env(register).await;
    e.script(vec![text_reply("V..... libx265")]).await;
    let res = e
        .call(
            "run_help_command",
            json!({"mode": "ffmpeg", "text": "-encoders"}),
        )
        .await;
    assert_eq!(e.url(0).await, "/api/v2/run-help-command");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"mode": "ffmpeg", "text": "-encoders"}})
    );
    assert_eq!(res.text, "V..... libx265");
}

#[tokio::test]
async fn restart_ui_uses_get_and_restart_server_uses_post() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call("restart_ui", json!({})).await;
    assert_eq!(e.method(0).await, "GET");
    e.call("restart_server", json!({})).await;
    assert_eq!(e.method(1).await, "POST");
}

#[tokio::test]
async fn returns_an_error_envelope_when_the_server_rejects_the_request() {
    let e = default_env(register).await;
    e.script(vec![error_reply(403, "invalid api key")]).await;
    let res = e.call("get_status", json!({})).await;
    assert!(res.is_error);
    assert!(res.text.contains("invalid api key"));
    assert_eq!(res.text, "Error: 403 Forbidden: invalid api key");
}

#[tokio::test]
async fn check_for_update_refuses_to_download_or_apply_by_default() {
    let e = env(register, false).await;
    e.script(vec![]).await;
    for args in [
        json!({"download_update": true}),
        json!({"apply_update": true}),
    ] {
        let res = e.call("check_for_update", args).await;
        assert!(res.is_error);
        assert!(res.text.contains("TDARR_ALLOW_DESTRUCTIVE"));
        assert!(!res.text.starts_with("Error:"));
    }
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn check_for_update_still_checks_by_default() {
    let e = env(register, false).await;
    e.script(vec![json_reply(json!({"updateAvailable": false}))])
        .await;
    e.call("check_for_update", json!({})).await;
    assert_eq!(
        e.body(0).await,
        json!({"downloadUpdate": false, "applyUpdate": false, "resetUpdater": false})
    );
}

#[tokio::test]
async fn does_not_register_run_help_command_or_the_restart_tools_by_default() {
    let names = names(register, false);
    for name in [
        "run_help_command",
        "restart_server",
        "restart_ui",
        "relaunch_server",
    ] {
        assert!(!names.contains(&name), "{name}");
    }
}

#[tokio::test]
async fn post_only_system_tools_hit_their_endpoints() {
    for (tool, path) in [
        ("get_server_time", "/api/v2/get-time-now"),
        ("get_db_statuses", "/api/v2/get-db-statuses"),
        ("get_process_info", "/api/v2/get-process-info"),
        ("get_performance_stats", "/api/v2/performance-stats"),
        ("get_package_index", "/api/v2/updater/package-index"),
        ("relaunch_server", "/api/v2/updater/relaunch"),
    ] {
        let e = default_env(register).await;
        e.script(vec![json_reply(json!({"ok": true}))]).await;
        e.call(tool, json!({})).await;
        assert_eq!(e.url(0).await, path, "{tool}");
        assert_eq!(e.method(0).await, "POST", "{tool}");
    }
}
