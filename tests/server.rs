mod common;
use common::*;
use serde_json::{json, Value};
use tdarr_mcp::registry::{Ann, Registry};
use tdarr_mcp::server::{build_registry, TdarrServer};
use tdarr_mcp::tools::*;

type Register = fn(&mut Registry);

const GROUPS: [(&str, Register); 11] = [
    ("system", system::register),
    ("nodes", nodes::register),
    ("libraries", libraries::register),
    ("files", files::register),
    ("stats", stats::register),
    ("plugins", plugins::register),
    ("flows", flows::register),
    ("reports", reports::register),
    ("backups", backups::register),
    ("automations", automations::register),
    ("db", db::register),
];

fn safe(group: &str) -> Vec<&'static str> {
    match group {
        "system" => vec![
            "get_status",
            "get_server_time",
            "get_server_log",
            "get_resource_stats",
            "get_db_statuses",
            "get_process_info",
            "get_performance_stats",
            "check_for_update",
            "get_package_index",
        ],
        "nodes" => vec![
            "list_nodes",
            "get_node_log",
            "get_dispatch_readiness",
            "update_node",
            "alter_worker_limit",
            "cancel_worker_item",
        ],
        "libraries" => vec![
            "list_libraries",
            "get_library",
            "scan_library",
            "get_scanner_status",
            "kill_scanner",
            "toggle_folder_watch",
            "toggle_schedule",
            "update_schedule_block",
            "manage_library_plugin",
            "manage_codec_exclusion",
            "list_subdirectories",
            "verify_folder_exists",
        ],
        "files" => vec![
            "search_files",
            "get_file",
            "query_table",
            "rescan_file",
            "scan_file_details",
            "create_sample",
            "requeue_files",
            "bulk_update_files",
            "find_duplicates",
            "stop_find_duplicates",
        ],
        "stats" => vec![
            "get_pie_stats",
            "get_stream_stats",
            "get_space_saved",
            "get_worker_verdict_history",
            "get_resource_history",
            "get_worker_history",
        ],
        "plugins" => vec![
            "search_plugins",
            "search_flow_plugins",
            "search_flow_templates",
            "read_plugin",
            "verify_plugin",
            "list_plugin_repo_versions",
        ],
        "flows" => vec!["list_flows", "get_flow"],
        "reports" => vec![
            "search_job_reports",
            "get_job_report",
            "list_file_job_reports",
            "read_job_report_file",
        ],
        "backups" => vec![
            "list_backups",
            "create_backup",
            "get_backup_status",
            "reset_backup_status",
        ],
        "automations" => vec!["list_automations", "get_automation", "run_automation"],
        "db" => vec!["query_database"],
        other => panic!("{other}"),
    }
}

const GATED: [&str; 22] = [
    "relaunch_server",
    "restart_server",
    "restart_ui",
    "run_help_command",
    "kill_worker",
    "restart_node",
    "disconnect_node",
    "remove_library_files",
    "set_staged_verdict",
    "delete_file",
    "bulk_delete_files",
    "delete_unhealthy_files",
    "delete_cache_file",
    "save_plugin",
    "create_plugin",
    "copy_community_plugin_to_local",
    "delete_plugin",
    "update_community_plugins",
    "sync_plugins_to_nodes",
    "delete_job_report",
    "delete_job_reports",
    "delete_backup",
];

fn full(destructive: bool) -> Registry {
    let server = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(wiremock::MockServer::start());
    build_registry(ctx_for(&server, destructive))
}

#[test]
fn registers_every_tool_group_without_throwing() {
    assert!(!full(false).names().is_empty());
}

#[test]
fn lists_every_tool_for_the_api_contract_check() {
    let names: Vec<String> = full(true).names().into_iter().map(String::from).collect();
    assert!(names.len() > 50);
    log_tools(&names);
}

#[test]
fn has_no_duplicate_tool_names_across_groups() {
    let mut seen = std::collections::HashSet::new();
    let mut duplicates = Vec::new();
    for (_, register) in GROUPS {
        for name in names(register, true) {
            if !seen.insert(name) {
                duplicates.push(name);
            }
        }
    }
    assert!(duplicates.is_empty(), "{duplicates:?}");
    assert_eq!(seen.len(), 85);
}

#[test]
fn gives_every_tool_a_description_that_names_what_it_does() {
    for (_, register) in GROUPS {
        let r = registry_of(register, true);
        for e in r.entries() {
            assert!(
                e.description.len() > 40,
                "{} has a too-short description",
                e.name
            );
        }
    }
}

fn registry_of(register: Register, destructive: bool) -> Registry {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let server = rt.block_on(wiremock::MockServer::start());
    let mut r = Registry::new(ctx_for(&server, destructive));
    register(&mut r);
    r
}

#[test]
fn never_exposes_the_user_or_api_key_collections_through_query_database() {
    let r = registry_of(db::register, true);
    let schema = r.entry("query_database").unwrap().schema.input_schema();
    let collections = schema["properties"]["collection"]["enum"]
        .as_array()
        .unwrap();
    assert_eq!(collections.len(), 12);
    assert!(!collections.contains(&json!("UsersJSONDB")));
    assert!(!collections.contains(&json!("ApiKeysJSONDB")));
}

#[test]
fn gives_every_tool_annotations_with_an_explicit_read_only_hint() {
    for (_, register) in GROUPS {
        for e in registry_of(register, true).entries() {
            let ann = serde_json::to_value(e.ann.to_tool()).unwrap();
            assert!(
                ann["readOnlyHint"].is_boolean(),
                "{} has no readOnlyHint",
                e.name
            );
            if ann["readOnlyHint"] == json!(true) {
                assert!(
                    ann["destructiveHint"].is_null() || ann["destructiveHint"] == json!(false),
                    "{} is read-only and destructive",
                    e.name
                );
            } else {
                assert!(
                    ann["destructiveHint"].is_boolean(),
                    "{} has no destructiveHint",
                    e.name
                );
            }
        }
    }
}

#[test]
fn registers_exactly_the_non_destructive_tools_when_the_flag_is_off() {
    for (group, register) in GROUPS {
        assert_eq!(names(register, false), safe(group), "{group}");
    }
}

#[test]
fn adds_exactly_the_gated_tools_when_the_flag_is_on() {
    let mut added = Vec::new();
    for (_, register) in GROUPS {
        let off = names(register, false);
        for name in names(register, true) {
            if !off.contains(&name) {
                added.push(name);
            }
        }
    }
    assert_eq!(added, GATED);
}

#[test]
fn leaves_no_destructive_annotation_outside_the_gate() {
    for (_, register) in GROUPS {
        for e in registry_of(register, false).entries() {
            assert_ne!(
                e.ann,
                Ann::Destructive,
                "{} is destructive but ungated",
                e.name
            );
        }
    }
}

#[test]
fn marks_every_gated_tool_as_destructive() {
    for (_, register) in GROUPS {
        for e in registry_of(register, true).entries() {
            if GATED.contains(&e.name) {
                assert_eq!(e.ann, Ann::Destructive, "{}", e.name);
            }
        }
    }
}

#[test]
fn the_server_hides_the_gated_tools_unless_destructive_is_enabled() {
    let off = full(false).names();
    let on = full(true).names();
    let expected: Vec<&str> = GROUPS.iter().flat_map(|(g, _)| safe(g)).collect();
    assert_eq!(off, expected);
    let added: Vec<&str> = on.iter().copied().filter(|n| !off.contains(n)).collect();
    assert_eq!(added, GATED);
}

#[test]
fn passes_annotations_through_to_the_server_for_every_tool() {
    let server = TdarrServer::new(full(true));
    use rmcp::ServerHandler;
    for name in full(true).names() {
        let tool = server.get_tool(name).unwrap();
        let ann = serde_json::to_value(tool.annotations.unwrap()).unwrap();
        assert!(ann["readOnlyHint"].is_boolean(), "{name}");
    }
    let status = server.get_tool("get_status").unwrap();
    assert_eq!(
        serde_json::to_value(status.annotations.unwrap()).unwrap(),
        json!({"readOnlyHint": true})
    );
}

#[test]
fn every_tool_has_an_object_schema() {
    for e in full(true).entries() {
        assert_eq!(e.schema.input_schema()["type"], "object", "{}", e.name);
    }
}

#[tokio::test]
async fn unknown_tools_and_invalid_arguments_are_reported_as_tool_errors() {
    let s = wiremock::MockServer::start().await;
    let r = build_registry(ctx_for(&s, true));
    let out = r.call("nonexistent", None).await;
    assert!(out.is_error);
    assert_eq!(out.text, "MCP error -32602: Tool nonexistent not found");
    let out = r
        .call("get_server_log", json!({"lines": "a"}).as_object().cloned())
        .await;
    assert_eq!(
        out.text,
        "MCP error -32602: Input validation error: Invalid arguments for tool get_server_log: Invalid input: expected number, received string at lines"
    );
    assert!(out.is_error);
}

#[tokio::test]
async fn gated_tools_are_not_found_when_destructive_tools_are_off() {
    let s = wiremock::MockServer::start().await;
    let r = build_registry(ctx_for(&s, false));
    let out = r
        .call("delete_file", json!({"file_id": "/a"}).as_object().cloned())
        .await;
    assert!(out.is_error);
    assert_eq!(out.text, "MCP error -32602: Tool delete_file not found");
    assert!(s.received_requests().await.unwrap().is_empty());
}

#[test]
fn tool_schemas_serialize_in_the_expected_order() {
    let r = full(true);
    let schema = Value::Object(r.entry("get_server_log").unwrap().schema.input_schema());
    assert_eq!(
        serde_json::to_string(&schema).unwrap(),
        r#"{"$schema":"http://json-schema.org/draft-07/schema#","type":"object","properties":{"lines":{"description":"Number of trailing lines to return (default 100; use 0 for the full log)","type":"integer","minimum":0,"maximum":9007199254740991}}}"#
    );
}
