mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::files::register;

#[tokio::test]
async fn search_files_defaults_the_size_bounds_and_summarizes_the_matches() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!([{
        "_id": "/media/a.mkv",
        "file": "/media/a.mkv",
        "DB": "lib1",
        "file_size": 8000,
        "video_codec_name": "h264",
        "ffProbeData": {"streams": [{}]}
    }]))])
    .await;
    let res = e.call("search_files", json!({"search": "a.mkv"})).await;
    assert_eq!(e.url(0).await, "/api/v2/search-db");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"string": "a.mkv", "greaterThanGB": 0, "lessThanGB": 10000}})
    );
    assert_eq!(
        parsed(&res),
        json!([{"_id": "/media/a.mkv", "file": "/media/a.mkv", "library": "lib1", "sizeMB": 8000, "video": "h264"}])
    );
}

#[tokio::test]
async fn search_files_honours_explicit_size_bounds_and_detailed() {
    let e = default_env(register).await;
    let raw = json!([{"_id": "/media/a.mkv", "ffProbeData": {"streams": []}}]);
    e.script(vec![json_reply(raw.clone())]).await;
    let res = e
        .call(
            "search_files",
            json!({"search": "", "greater_than_gb": 5, "less_than_gb": 50, "detailed": true}),
        )
        .await;
    assert_eq!(
        e.body(0).await["data"],
        json!({"string": "", "greaterThanGB": 5, "lessThanGB": 50})
    );
    assert_eq!(parsed(&res), raw);
}

#[tokio::test]
async fn get_file_reads_the_file_collection_by_path() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"_id": "/media/a.mkv"}))])
        .await;
    e.call("get_file", json!({"file_id": "/media/a.mkv"})).await;
    assert_eq!(
        e.body(0).await["data"],
        json!({"collection": "FileJSONDB", "mode": "getById", "docID": "/media/a.mkv"})
    );
}

#[tokio::test]
async fn query_table_encodes_the_client_type_and_fills_in_table_defaults() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"array": []}))]).await;
    e.call("query_table", json!({"client_type": "status/table"}))
        .await;
    assert_eq!(e.url(0).await, "/api/v2/client/status%2Ftable");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"start": 0, "pageSize": 25, "filters": [], "sorts": [], "opts": {}}})
    );
}

#[tokio::test]
async fn query_table_forwards_paging_filters_sorts_and_opts() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"array": []}))]).await;
    e.call(
        "query_table",
        json!({
            "client_type": "status",
            "start": 50,
            "page_size": 10,
            "filters": [{"id": "file", "value": "Movie"}],
            "sorts": [{"id": "file_size", "desc": true}],
            "opts": {"table": "table1", "dbID": "lib1"}
        }),
    )
    .await;
    assert_eq!(
        e.body(0).await["data"],
        json!({
            "start": 50,
            "pageSize": 10,
            "filters": [{"id": "file", "value": "Movie"}],
            "sorts": [{"id": "file_size", "desc": true}],
            "opts": {"table": "table1", "dbID": "lib1"}
        })
    );
}

#[tokio::test]
async fn rescan_file_sends_id_and_db() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "rescan_file",
        json!({"file_id": "/media/a.mkv", "library_id": "lib1"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/rescan-file");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"_id": "/media/a.mkv", "DB": "lib1"}})
    );
}

#[tokio::test]
async fn scan_file_details_defaults_to_exiftool_and_mediainfo_only() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"_id": "/media/a.mkv"}))])
        .await;
    e.call("scan_file_details", json!({"file_path": "/media/a.mkv"}))
        .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {
            "scanTypes": {"exifToolScan": true, "mediaInfoScan": true, "closedCaptionScan": false},
            "file": {"file": "/media/a.mkv"}
        }})
    );
}

#[tokio::test]
async fn requeue_files_maps_its_arguments_onto_set_all_status() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call(
        "requeue_files",
        json!({"library_id": "lib1", "table": "table2", "mode": "TranscodeDecisionMaker", "process_status": "Queued"}),
    )
    .await;
    e.call(
        "requeue_files",
        json!({"library_id": "lib1", "table": "table5", "mode": "HealthCheck", "process_status": "Queued"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/set-all-status");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"dbID": "lib1", "mode": "TranscodeDecisionMaker", "table": "table2", "processStatus": "Queued"}})
    );
    assert_eq!(
        e.body(1).await,
        json!({"data": {"dbID": "lib1", "mode": "HealthCheck", "table": "table5", "processStatus": "Queued"}})
    );
}

#[tokio::test]
async fn requeue_files_rejects_an_unknown_mode_before_any_request() {
    let e = default_env(register).await;
    let res = e
        .call(
            "requeue_files",
            json!({"library_id": "lib1", "table": "table2", "mode": "transcode", "process_status": "Queued"}),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn bulk_update_files_sends_file_ids_and_updated_obj() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "bulk_update_files",
        json!({"file_ids": ["/a.mkv", "/b.mkv"], "updates": {"holdUntil": 0}}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"fileIds": ["/a.mkv", "/b.mkv"], "updatedObj": {"holdUntil": 0}}})
    );
}

#[tokio::test]
async fn delete_file_wraps_the_id_in_a_file_object() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call("delete_file", json!({"file_id": "/media/a.mkv"}))
        .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"file": {"_id": "/media/a.mkv"}}})
    );
}

#[tokio::test]
async fn bulk_delete_files_and_delete_unhealthy_files_hit_their_endpoints() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call("bulk_delete_files", json!({"file_ids": ["/a.mkv"]}))
        .await;
    assert_eq!(e.url(0).await, "/api/v2/bulk-delete-files");
    e.call("delete_unhealthy_files", json!({"table": "table6"}))
        .await;
    assert_eq!(e.url(1).await, "/api/v2/delete-unhealthy-files");
    assert_eq!(e.body(1).await, json!({"data": {"table": "table6"}}));
}

#[tokio::test]
async fn set_staged_verdict_passes_the_staged_item_through_as_obj() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "set_staged_verdict",
        json!({"item": {"_id": "/media/a.mkv"}, "verdict": "Accept"}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"obj": {"_id": "/media/a.mkv"}, "verdict": "Accept"}})
    );
}

#[tokio::test]
async fn find_duplicates_omits_the_optional_detection_fields_when_unset() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call("find_duplicates", json!({"threshold": 0.9, "count": 2}))
        .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"threshold": 0.9, "count": 2}})
    );
}

#[tokio::test]
async fn find_duplicates_forwards_the_sha256_options() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "find_duplicates",
        json!({"threshold": 0.9, "count": 2, "detection_method": "sha256", "hash_amount": "100MB"}),
    )
    .await;
    assert_eq!(
        e.body(0).await["data"],
        json!({"threshold": 0.9, "count": 2, "detectionMethod": "sha256", "sha256HashAmount": "100MB"})
    );
}

#[tokio::test]
async fn stop_find_duplicates_uses_get() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call("stop_find_duplicates", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/stop-dedupe");
    assert_eq!(e.method(0).await, "GET");
}

#[tokio::test]
async fn query_table_rejects_the_write_capable_opts_by_default_without_sending_a_request() {
    let e = env(register, false).await;
    e.script(vec![]).await;
    for opts in [
        json!({"table": "table1", "setAll": true, "updatedObj": {"TranscodeDecisionMaker": "Queued"}}),
        json!({"updatedObj": {}}),
        json!({"applyToAllStaged": true, "verdict": "accept"}),
        json!({"verdict": "reject"}),
        json!({"somethingNew": 1}),
    ] {
        let res = e
            .call("query_table", json!({"client_type": "files", "opts": opts}))
            .await;
        assert!(res.is_error);
        assert!(res.text.contains("TDARR_ALLOW_DESTRUCTIVE"));
    }
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn query_table_lists_every_rejected_opt_in_the_message() {
    let e = env(register, false).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "query_table",
            json!({"client_type": "files", "opts": {"a": 1, "table": "t", "b": 2}}),
        )
        .await;
    assert_eq!(
        res.text,
        "query_table is read-only: opts.a, opts.b not allowed. Set TDARR_ALLOW_DESTRUCTIVE=true to enable the write-capable options."
    );
}

#[tokio::test]
async fn query_table_still_reads_with_the_read_only_opts_by_default() {
    let e = env(register, false).await;
    e.script(vec![json_reply(json!({"array": []}))]).await;
    let opts = json!({"table": "table1", "dbID": "lib1", "property": "x", "fileMedium": "video", "csv": false});
    let res = e
        .call("query_table", json!({"client_type": "files", "opts": opts}))
        .await;
    assert!(!res.is_error);
    assert_eq!(e.body(0).await["data"]["opts"], opts);
}

#[tokio::test]
async fn query_table_describes_itself_as_read_only_by_default_and_as_writing_when_enabled() {
    let describe = |destructive: bool| {
        let server = tokio::runtime::Handle::current();
        let _ = server;
        let ctx = tdarr_mcp::registry::Ctx::new(tdarr_mcp::registry::CtxInner {
            client: tdarr_mcp::tdarr::client::TdarrClient::new("http://tdarr.local:8265", ""),
            allow_destructive: destructive,
        });
        let mut registry = tdarr_mcp::registry::Registry::new(ctx);
        register(&mut registry);
        let entry = registry.entry("query_table").unwrap();
        (entry.description.clone(), entry.ann)
    };
    let (description, ann) = describe(false);
    assert!(description.contains("Read-only"));
    assert_eq!(ann, tdarr_mcp::registry::Ann::Read);
    let (description, ann) = describe(true);
    assert!(description.contains("WRITES"));
    assert_eq!(ann, tdarr_mcp::registry::Ann::Destructive);
}

#[tokio::test]
async fn query_table_passes_the_write_capable_opts_through_when_destructive_tools_are_enabled() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({}))]).await;
    let opts = json!({"table": "table1", "setAll": true, "updatedObj": {"holdUntil": 0}});
    e.call("query_table", json!({"client_type": "files", "opts": opts}))
        .await;
    assert_eq!(e.body(0).await["data"]["opts"], opts);
}

#[tokio::test]
async fn create_sample_and_delete_cache_file_wrap_their_path_in_data() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({})), json_reply(json!({}))])
        .await;
    e.call("create_sample", json!({"file_path": "/media/a.mkv"}))
        .await;
    e.call("delete_cache_file", json!({"file": "/cache/a.mkv"}))
        .await;
    assert_eq!(e.url(0).await, "/api/v2/create-sample");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"filePath": "/media/a.mkv"}})
    );
    assert_eq!(e.url(1).await, "/api/v2/delete-cache-file");
    assert_eq!(e.body(1).await, json!({"data": {"file": "/cache/a.mkv"}}));
}
