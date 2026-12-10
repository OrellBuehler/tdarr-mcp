mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tools::libraries::register;

#[tokio::test]
async fn list_libraries_reads_the_library_collection_and_summarizes() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!([
        {"_id": "lib1", "name": "Movies", "folder": "/media/movies", "pluginIDs": [1, 2], "junk": true}
    ]))])
    .await;
    let res = e.call("list_libraries", json!({})).await;
    assert_eq!(e.url(0).await, "/api/v2/cruddb");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"collection": "LibrarySettingsJSONDB", "mode": "getAll"}})
    );
    assert_eq!(
        parsed(&res),
        json!([{"_id": "lib1", "name": "Movies", "folder": "/media/movies", "pluginCount": 2}])
    );
}

#[tokio::test]
async fn get_library_looks_the_record_up_by_id() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!({"_id": "lib1"}))]).await;
    e.call("get_library", json!({"library_id": "lib1"})).await;
    assert_eq!(
        e.body(0).await["data"],
        json!({"collection": "LibrarySettingsJSONDB", "mode": "getById", "docID": "lib1"})
    );
}

#[tokio::test]
async fn scan_library_resolves_the_library_folder_when_no_path_is_given() {
    let e = default_env(register).await;
    e.script(vec![
        json_reply(json!({"_id": "lib1", "folder": "/media/movies"})),
        text_reply("ok"),
    ])
    .await;
    e.call(
        "scan_library",
        json!({"library_id": "lib1", "mode": "scanFindNew"}),
    )
    .await;
    assert_eq!(e.url(1).await, "/api/v2/scan-files");
    assert_eq!(
        e.body(1).await,
        json!({"data": {"scanConfig": {"dbID": "lib1", "mode": "scanFindNew", "arrayOrPath": "/media/movies"}}})
    );
}

#[tokio::test]
async fn scan_library_uses_an_explicit_path_without_a_lookup() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "scan_library",
        json!({"library_id": "lib1", "mode": "scanFresh", "path": "/media/movies/2024"}),
    )
    .await;
    assert_eq!(e.count().await, 1);
    assert_eq!(
        e.body(0).await["data"]["scanConfig"]["arrayOrPath"],
        "/media/movies/2024"
    );
}

#[tokio::test]
async fn scan_library_sends_an_array_for_scan_folder_watcher() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "scan_library",
        json!({"library_id": "lib1", "mode": "scanFolderWatcher", "paths": ["/media/a.mkv", "/media/b.mkv"]}),
    )
    .await;
    assert_eq!(
        e.body(0).await["data"]["scanConfig"]["arrayOrPath"],
        json!(["/media/a.mkv", "/media/b.mkv"])
    );
}

#[tokio::test]
async fn scan_library_rejects_scan_folder_watcher_without_paths() {
    let e = default_env(register).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "scan_library",
            json!({"library_id": "lib1", "mode": "scanFolderWatcher"}),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(
        res.text,
        "scanFolderWatcher requires a non-empty 'paths' array of file paths"
    );
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn scan_library_errors_when_the_library_has_no_resolvable_folder() {
    let e = default_env(register).await;
    e.script(vec![json_reply(json!(null))]).await;
    let res = e
        .call(
            "scan_library",
            json!({"library_id": "lib1", "mode": "scanFindNew"}),
        )
        .await;
    assert!(res.is_error);
    assert!(res.text.contains("lib1"));
    assert_eq!(
        res.text,
        "Could not resolve the folder for library lib1; pass 'path'"
    );
}

#[tokio::test]
async fn remove_library_files_sends_the_library_id_as_db() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call("remove_library_files", json!({"library_id": "lib1"}))
        .await;
    assert_eq!(e.body(0).await, json!({"data": {"DB": "lib1"}}));
}

#[tokio::test]
async fn toggle_folder_watch_marks_the_request_as_user_triggered() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "toggle_folder_watch",
        json!({"library_id": "lib1", "folder": "/media/movies", "status": true}),
    )
    .await;
    assert_eq!(
        e.body(0).await,
        json!({"data": {"auto": false, "folder": "/media/movies", "dbID": "lib1", "status": true}})
    );
}

#[tokio::test]
async fn manage_library_plugin_adds_with_source_and_index() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok")]).await;
    e.call(
        "manage_library_plugin",
        json!({"library_id": "lib1", "plugin_id": "Tdarr_Plugin_x", "action": "add", "source": "Community", "index": 0}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/add-plugin-include");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"dbID": "lib1", "ele": "Tdarr_Plugin_x", "source": "Community", "index": 0}})
    );
}

#[tokio::test]
async fn manage_library_plugin_requires_source_and_index_to_add() {
    let e = default_env(register).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "manage_library_plugin",
            json!({"library_id": "lib1", "plugin_id": "p", "action": "add"}),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(res.text, "action 'add' requires both 'source' and 'index'");
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn manage_library_plugin_removes_and_toggles_through_the_right_endpoints() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call(
        "manage_library_plugin",
        json!({"library_id": "lib1", "plugin_id": "p", "action": "remove"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/remove-plugin-include");
    e.call(
        "manage_library_plugin",
        json!({"library_id": "lib1", "plugin_id": "p", "action": "update", "status": false}),
    )
    .await;
    assert_eq!(e.url(1).await, "/api/v2/update-plugin-include");
    assert_eq!(
        e.body(1).await,
        json!({"data": {"dbID": "lib1", "ele": "p", "status": false}})
    );
}

#[tokio::test]
async fn manage_codec_exclusion_builds_the_endpoint_from_action_and_stream() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"), text_reply("ok")]).await;
    e.call(
        "manage_codec_exclusion",
        json!({"library_id": "lib1", "stream": "audio", "codec": "aac", "action": "add"}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/add-audio-codec-exclude");
    assert_eq!(
        e.body(0).await,
        json!({"data": {"dbID": "lib1", "ele": "aac"}})
    );
    e.call(
        "manage_codec_exclusion",
        json!({"library_id": "lib1", "stream": "video", "codec": "hevc", "action": "update", "status": true}),
    )
    .await;
    assert_eq!(e.url(1).await, "/api/v2/update-video-codec-exclude");
    assert_eq!(
        e.body(1).await,
        json!({"data": {"dbID": "lib1", "ele": "hevc", "status": true}})
    );
}

#[tokio::test]
async fn manage_codec_exclusion_reaches_all_six_endpoints() {
    let e = default_env(register).await;
    e.script(vec![text_reply("ok"); 6]).await;
    let mut i = 0;
    for stream in ["video", "audio"] {
        for action in ["add", "remove", "update"] {
            e.call(
                "manage_codec_exclusion",
                json!({"library_id": "lib1", "stream": stream, "codec": "aac", "action": action, "status": true}),
            )
            .await;
            assert_eq!(
                e.url(i).await,
                format!("/api/v2/{action}-{stream}-codec-exclude")
            );
            i += 1;
        }
    }
}

#[tokio::test]
async fn manage_codec_exclusion_requires_a_status_to_update() {
    let e = default_env(register).await;
    e.script(vec![]).await;
    let res = e
        .call(
            "manage_codec_exclusion",
            json!({"library_id": "lib1", "stream": "video", "codec": "hevc", "action": "update"}),
        )
        .await;
    assert!(res.is_error);
    assert_eq!(res.text, "action 'update' requires 'status'");
    assert_eq!(e.count().await, 0);
}

#[tokio::test]
async fn list_subdirectories_and_verify_folder_exists_send_folder_path() {
    let e = default_env(register).await;
    e.script(vec![
        json_reply(json!({"valid": true, "folders": []})),
        json_reply(json!(true)),
    ])
    .await;
    e.call("list_subdirectories", json!({"folder_path": "/media"}))
        .await;
    assert_eq!(e.body(0).await, json!({"data": {"folderPath": "/media"}}));
    let res = e
        .call("verify_folder_exists", json!({"folder_path": "/media"}))
        .await;
    assert_eq!(e.url(1).await, "/api/v2/verify-folder-exists");
    assert_eq!(parsed(&res), json!(true));
}

#[tokio::test]
async fn scanner_and_schedule_tools_wrap_their_arguments_in_data() {
    let e = default_env(register).await;
    e.script(vec![
        json_reply(json!({})),
        json_reply(json!({})),
        json_reply(json!({})),
        json_reply(json!({})),
    ])
    .await;
    e.call("get_scanner_status", json!({"library_id": "lib1"}))
        .await;
    e.call("kill_scanner", json!({"library_id": "lib1"})).await;
    e.call(
        "toggle_schedule",
        json!({"library_id": "lib1", "start": 1, "end": 4, "type": "schedule"}),
    )
    .await;
    e.call(
        "update_schedule_block",
        json!({"library_id": "lib1", "block": "0:1", "status": true}),
    )
    .await;
    assert_eq!(e.url(0).await, "/api/v2/get-filescanner-status");
    assert_eq!(e.body(0).await, json!({"data": {"dbID": "lib1"}}));
    assert_eq!(e.url(1).await, "/api/v2/kill-file-scanner");
    assert_eq!(e.body(1).await, json!({"data": {"dbID": "lib1"}}));
    assert_eq!(e.url(2).await, "/api/v2/toggle-schedule");
    assert_eq!(
        e.body(2).await,
        json!({"data": {"dbID": "lib1", "start": 1, "end": 4, "type": "schedule"}})
    );
    assert_eq!(e.url(3).await, "/api/v2/update-schedule-block");
    assert_eq!(
        e.body(3).await,
        json!({"data": {"dbID": "lib1", "ele": "0:1", "status": true}})
    );
}
