use crate::prelude::*;
use crate::tdarr::client::CrudRequest;

const LIBRARIES: &str = "LibrarySettingsJSONDB";

pub fn register(r: &mut Registry) {
    r.tool(
        "list_libraries",
        "List the configured Tdarr libraries with their ID, name, source folder, priority, plugin stack or flow, and scanning settings. The library _id is the dbID every other library and file tool needs.",
        object(vec![("detailed", boolean().optional().describe("Return the full library records instead of the summary"))]),
        Ann::Read,
        |c, a| async move {
            let res = c.client.cruddb(CrudRequest { collection: LIBRARIES, mode: "getAll", doc_id: None }).await?;
            summarize_list(&res, summarize_library, a.bool("detailed").unwrap_or(false))
        },
    );

    r.tool(
        "get_library",
        "Get one library's full settings record — folders, filters, schedule, plugin stack or flow ID, transcode and health check options.",
        object(vec![("library_id", library_arg())]),
        Ann::Read,
        |c, a| async move {
            c.client.cruddb(CrudRequest { collection: LIBRARIES, mode: "getById", doc_id: Some(a.req("library_id")) }).await
        },
    );

    r.tool(
        "scan_library",
        "Start a file scan on a library (POST /api/v2/scan-files). 'scanFindNew' adds files not yet in the database, 'scanFresh' rescans everything from scratch, and 'scanFolderWatcher' scans a specific list of file paths. Scanning is asynchronous — poll get_scanner_status for progress.",
        object(vec![
            ("library_id", library_arg()),
            ("mode", string_enum(&["scanFresh", "scanFindNew", "scanFolderWatcher"]).describe("Scan mode. scanFresh discards existing scan results for the library.")),
            ("path", string().optional().describe("Folder to scan, for scanFresh and scanFindNew. Defaults to the library's own folder.")),
            ("paths", array(string()).optional().describe("Explicit list of file paths, required for scanFolderWatcher")),
        ]),
        Ann::Write,
        |c, a| async move {
            let library_id = a.req("library_id");
            let mode = a.req("mode");
            let target = if mode == "scanFolderWatcher" {
                match a.get("paths") {
                    Some(paths) if paths.as_array().is_some_and(|p| !p.is_empty()) => paths.clone(),
                    _ => return Err(Error::text("scanFolderWatcher requires a non-empty 'paths' array of file paths")),
                }
            } else if let Some(path) = a.str("path").filter(|p| !p.is_empty()) {
                json!(path)
            } else {
                let lib = c.client.cruddb(CrudRequest { collection: LIBRARIES, mode: "getById", doc_id: Some(library_id) }).await?;
                match prop(&lib, "folder").filter(|f| truthy(f)) {
                    Some(folder) => folder.clone(),
                    None => return Err(Error::text(format!("Could not resolve the folder for library {library_id}; pass 'path'"))),
                }
            };
            post_data(&c, "/api/v2/scan-files", json!({"scanConfig": {"dbID": library_id, "mode": mode, "arrayOrPath": target}})).await
        },
    );

    r.tool(
        "get_scanner_status",
        "Get the progress of a library's file scanner (POST /api/v2/get-filescanner-status). Poll this after scan_library.",
        object(vec![("library_id", library_arg())]),
        Ann::Read,
        |c, a| async move { post_data(&c, "/api/v2/get-filescanner-status", json!({"dbID": a.req("library_id")})).await },
    );

    r.tool(
        "kill_scanner",
        "Stop a library's file scanner mid-run (POST /api/v2/kill-file-scanner).",
        object(vec![("library_id", library_arg())]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(
                &c,
                "/api/v2/kill-file-scanner",
                json!({"dbID": a.req("library_id")}),
            )
            .await
        },
    );

    r.tool(
        "toggle_folder_watch",
        "Enable or disable folder watching for one of a library's folders (POST /api/v2/toggle-folder-watch).",
        object(vec![
            ("library_id", library_arg()),
            ("folder", string().describe("Path of the folder to watch, as configured on the library")),
            ("status", boolean().describe("true to enable watching, false to disable")),
        ]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(&c, "/api/v2/toggle-folder-watch", json!({"auto": false, "folder": a.req("folder"), "dbID": a.req("library_id"), "status": a.bool("status")})).await
        },
    );

    r.tool(
        "toggle_schedule",
        "Turn a contiguous range of hour blocks in a library's weekly schedule on or off (POST /api/v2/toggle-schedule). The schedule controls when Tdarr is allowed to process the library.",
        object(vec![
            ("library_id", library_arg()),
            ("start", int().describe("Index of the first schedule block in the range")),
            ("end", int().describe("Index of the last schedule block in the range")),
            ("type", string().describe("Schedule type the range belongs to, as used by the Tdarr UI")),
        ]),
        Ann::Write,
        |c, a| async move {
            post_data(&c, "/api/v2/toggle-schedule", json!({"dbID": a.req("library_id"), "start": a.value("start"), "end": a.value("end"), "type": a.req("type")})).await
        },
    );

    r.tool(
        "update_schedule_block",
        "Enable or disable a single block in a library's weekly schedule (POST /api/v2/update-schedule-block).",
        object(vec![
            ("library_id", library_arg()),
            ("block", string().describe("Schedule block identifier, as stored on the library record")),
            ("status", boolean().describe("true to allow processing in this block, false to block it")),
        ]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(&c, "/api/v2/update-schedule-block", json!({"dbID": a.req("library_id"), "ele": a.req("block"), "status": a.bool("status")})).await
        },
    );

    r.tool(
        "manage_library_plugin",
        "Add, remove or enable/disable a classic plugin in a library's plugin stack. Adding requires the plugin source and the position in the stack; get the plugin IDs from search_plugins. Libraries that use a flow instead of a classic stack are not affected.",
        object(vec![
            ("library_id", library_arg()),
            ("plugin_id", string().describe("Plugin ID, from search_plugins")),
            ("action", string_enum(&["add", "remove", "update"]).describe("add appends to the stack, remove deletes it, update toggles its enabled state")),
            ("source", string().optional().describe("Plugin source ('Community' or 'Local'), required for action 'add'")),
            ("index", int().optional().describe("Position in the plugin stack, required for action 'add'")),
            ("status", boolean().optional().describe("Enabled state, required for action 'update'")),
        ]),
        Ann::Write,
        |c, a| async move {
            let library_id = a.req("library_id");
            let plugin_id = a.req("plugin_id");
            match a.req("action") {
                "add" => {
                    let (Some(source), Some(index)) = (a.get("source"), a.get("index")) else {
                        return Err(Error::text("action 'add' requires both 'source' and 'index'"));
                    };
                    post_data(&c, "/api/v2/add-plugin-include", json!({"dbID": library_id, "ele": plugin_id, "source": source, "index": index})).await
                }
                "update" => {
                    let Some(status) = a.get("status") else {
                        return Err(Error::text("action 'update' requires 'status'"));
                    };
                    post_data(&c, "/api/v2/update-plugin-include", json!({"dbID": library_id, "ele": plugin_id, "status": status})).await
                }
                _ => post_data(&c, "/api/v2/remove-plugin-include", json!({"dbID": library_id, "ele": plugin_id})).await,
            }
        },
    );

    r.tool(
        "manage_codec_exclusion",
        "Add, remove or toggle a codec in a library's basic transcoding include/exclude list. Applies to the basic (non-plugin) video or audio transcode settings of the library.",
        object(vec![
            ("library_id", library_arg()),
            ("stream", string_enum(&["video", "audio"]).describe("Which codec list to change")),
            ("codec", string().describe("Codec name, e.g. 'hevc', 'h264', 'aac'")),
            ("action", string_enum(&["add", "remove", "update"]).describe("add puts the codec in the list, remove takes it out, update toggles it")),
            ("status", boolean().optional().describe("Enabled state, required for action 'update'")),
        ]),
        Ann::Write,
        |c, a| async move {
            let action = a.req("action");
            let status = a.get("status");
            if action == "update" && status.is_none() {
                return Err(Error::text("action 'update' requires 'status'"));
            }
            let path = format!("/api/v2/{}-{}-codec-exclude", action, a.req("stream"));
            let data = object_of(vec![
                ("dbID", Some(json!(a.req("library_id")))),
                ("ele", Some(json!(a.req("codec")))),
                ("status", if action == "update" { status.cloned() } else { None }),
            ]);
            post_data(&c, &path, data).await
        },
    );

    r.tool(
        "list_subdirectories",
        "List the subfolders of a path as seen by Tdarr Server (POST /api/v2/get-subdirectories). Use it to discover the paths a library can point at — the server sees container paths, not host paths.",
        object(vec![("folder_path", string().describe("Folder path to list, as visible to Tdarr Server"))]),
        Ann::Read,
        |c, a| async move { post_data(&c, "/api/v2/get-subdirectories", json!({"folderPath": a.req("folder_path")})).await },
    );

    r.tool(
        "verify_folder_exists",
        "Check whether a folder exists and is readable by Tdarr Server (POST /api/v2/verify-folder-exists). Returns a boolean.",
        object(vec![("folder_path", string().describe("Folder path to check, as visible to Tdarr Server"))]),
        Ann::Read,
        |c, a| async move { post_data(&c, "/api/v2/verify-folder-exists", json!({"folderPath": a.req("folder_path")})).await },
    );

    if !r.ctx.allow_destructive {
        return;
    }

    r.tool(
        "remove_library_files",
        "Remove every file record of a library from the Tdarr database (POST /api/v2/remove-library-files). Files on disk are NOT touched — this only clears the scan results, which then have to be rebuilt with scan_library. Ask the user before calling this.",
        object(vec![("library_id", library_arg())]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/remove-library-files", json!({"DB": a.req("library_id")})).await },
    );
}
