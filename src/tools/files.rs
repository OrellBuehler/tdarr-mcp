use crate::prelude::*;
use crate::tdarr::client::CrudRequest;

const FILES: &str = "FileJSONDB";
const READ_OPTS: [&str; 6] = ["table", "property", "fileMedium", "detail", "dbID", "csv"];

pub fn register(r: &mut Registry) {
    let allow = r.ctx.allow_destructive;

    r.tool(
        "search_files",
        "Search the Tdarr file database by filename substring and file size (POST /api/v2/search-db). Returns one summarized record per match: path, library, container, size, codecs, and transcode/health status.",
        object(vec![
            ("search", string().describe("Substring to match against the file path (empty for no filter)")),
            ("greater_than_gb", number().optional().describe("Only files larger than this (default 0)")),
            ("less_than_gb", number().optional().describe("Only files smaller than this (default 10000)")),
            ("detailed", boolean().optional().describe("Return the full records, including ffProbe and MediaInfo data")),
        ]),
        Ann::Read,
        |c, a| async move {
            let res = post_data(&c, "/api/v2/search-db", json!({
                "string": a.req("search"),
                "greaterThanGB": a.value("greater_than_gb").unwrap_or(json!(0)),
                "lessThanGB": a.value("less_than_gb").unwrap_or(json!(10000)),
            })).await?;
            summarize_list(&res, summarize_file, a.bool("detailed").unwrap_or(false))
        },
    );

    r.tool(
        "get_file",
        "Get one file's full database record — ffProbe output, MediaInfo, transcode and health check history, and the current queue status.",
        object(vec![("file_id", string().describe("File ID, which is the file's full path as Tdarr Server sees it"))]),
        Ann::Read,
        |c, a| async move {
            c.client.cruddb(CrudRequest { collection: FILES, mode: "getById", doc_id: Some(a.req("file_id")) }).await
        },
    );

    r.tool(
        "query_table",
        if allow {
            "Query or bulk-update one of the paginated tables behind the Tdarr UI (POST /api/v2/client/{client_type}) with server-side filtering, sorting and paging. The valid client_type and opts.table values are the ones the Tdarr UI uses for that page. This endpoint also WRITES: opts.setAll with opts.updatedObj rewrites every matching file record, and opts.applyToAllStaged with opts.verdict resolves every staged item — confirm with the user before sending any of those. Prefer search_files for plain file lookups.".to_string()
        } else {
            format!("Read one of the paginated tables behind the Tdarr UI (POST /api/v2/client/{{client_type}}) with server-side filtering, sorting and paging. Read-only: opts only accepts {}; the bulk-write options of this endpoint (setAll, updatedObj, applyToAllStaged, verdict) are rejected unless the server is started with TDARR_ALLOW_DESTRUCTIVE=true. The valid client_type and opts.table values are the ones the Tdarr UI uses for that page. Prefer search_files for plain file lookups.", READ_OPTS.join(", "))
        },
        object(vec![
            ("client_type", string().describe("The client endpoint segment, i.e. the UI table being queried")),
            ("start", int().min(0).optional().describe("Row offset (default 0)")),
            ("page_size", int().min(1).optional().describe("Rows per page (default 25)")),
            ("filters", filter_list().optional().describe("Column filters, e.g. [{ id: 'file', value: 'Movie' }]")),
            ("sorts", array(object(vec![("id", string()), ("desc", boolean())])).optional().describe("Sort order, e.g. [{ id: 'file_size', desc: true }]")),
            ("opts", record().optional().describe("Endpoint-specific options, e.g. { table: 'table1', dbID: '<libraryId>' }. Tdarr's file tables are table1 transcode queue, table2 transcode success, table3 transcode error, table4 health check queue, table5 health check success, table6 health check error.")),
        ]),
        if allow { Ann::Destructive } else { Ann::Read },
        move |c, a| async move {
            if !allow {
                let rejected: Vec<&str> = a
                    .get("opts")
                    .and_then(Value::as_object)
                    .map(|m| m.keys().map(String::as_str).filter(|k| !READ_OPTS.contains(k)).collect())
                    .unwrap_or_default();
                if !rejected.is_empty() {
                    return Err(Error::text(format!(
                        "query_table is read-only: opts.{} not allowed. Set TDARR_ALLOW_DESTRUCTIVE=true to enable the write-capable options.",
                        rejected.join(", opts.")
                    )));
                }
            }
            let path = format!("/api/v2/client/{}", encode_uri_component(a.req("client_type")));
            post_data(&c, &path, json!({
                "start": a.value("start").unwrap_or(json!(0)),
                "pageSize": a.value("page_size").unwrap_or(json!(25)),
                "filters": a.value("filters").unwrap_or(json!([])),
                "sorts": a.value("sorts").unwrap_or(json!([])),
                "opts": a.value("opts").unwrap_or(json!({})),
            })).await
        },
    );

    r.tool(
        "rescan_file",
        "Rescan a single file so Tdarr refreshes its ffProbe data and queue status (POST /api/v2/rescan-file). Use it after changing a file on disk outside Tdarr.",
        object(vec![
            ("file_id", string().describe("File ID (full path), from search_files")),
            ("library_id", string().describe("Library ID (dbID) the file belongs to")),
        ]),
        Ann::Idempotent,
        |c, a| async move { post_data(&c, "/api/v2/rescan-file", json!({"_id": a.req("file_id"), "DB": a.req("library_id")})).await },
    );

    r.tool(
        "scan_file_details",
        "Run ExifTool, MediaInfo and/or a closed-caption scan against one file and return the results (POST /api/v2/scan-individual-file). Works on any path the server can read, whether or not it is in a library.",
        object(vec![
            ("file_path", string().describe("Full file path, as Tdarr Server sees it")),
            ("exiftool", boolean().optional().describe("Run an ExifTool scan (default true)")),
            ("mediainfo", boolean().optional().describe("Run a MediaInfo scan (default true)")),
            ("closed_captions", boolean().optional().describe("Scan for closed captions (default false; this one is slow)")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/scan-individual-file", json!({
                "scanTypes": {
                    "exifToolScan": a.bool("exiftool").unwrap_or(true),
                    "mediaInfoScan": a.bool("mediainfo").unwrap_or(true),
                    "closedCaptionScan": a.bool("closed_captions").unwrap_or(false),
                },
                "file": {"file": a.req("file_path")},
            })).await
        },
    );

    r.tool(
        "create_sample",
        "Create a 30 second sample of a file (POST /api/v2/create-sample) and return the path of the sample. Useful for testing a plugin stack or flow on a short clip before running it on a whole library.",
        object(vec![("file_path", string().describe("Full file path, as Tdarr Server sees it"))]),
        Ann::Write,
        |c, a| async move { post_data(&c, "/api/v2/create-sample", json!({"filePath": a.req("file_path")})).await },
    );

    r.tool(
        "requeue_files",
        "Requeue every file of a library for transcoding or health checking (POST /api/v2/set-all-status). Tdarr's file tables are table1 transcode queue, table2 transcode success, table3 transcode error, table4 health check queue, table5 health check success, table6 health check error. The endpoint requires a table but does not limit the files to it: naming an error or success table still re-runs the whole library. To requeue only some files, use bulk_update_files.",
        object(vec![
            ("library_id", library_arg()),
            ("table", string().describe("Table name the endpoint requires, e.g. 'table2'; it does not narrow which files are requeued")),
            ("mode", string_enum(&["TranscodeDecisionMaker", "HealthCheck"]).describe("'TranscodeDecisionMaker' requeues for transcoding, 'HealthCheck' for health checking")),
            ("process_status", string().describe("Status to set on the files, e.g. 'Queued' to put them back in the queue")),
        ]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(&c, "/api/v2/set-all-status", json!({"dbID": a.req("library_id"), "mode": a.req("mode"), "table": a.req("table"), "processStatus": a.req("process_status")})).await
        },
    );

    r.tool(
        "bulk_update_files",
        "Update fields on specific file records by ID (POST /api/v2/bulk-update-files). The update object is merged into every listed file — e.g. { holdUntil: 0 } to release a hold, or { TranscodeDecisionMaker: 'Queued' } to requeue just those files.",
        object(vec![
            ("file_ids", array(string()).min(1).describe("File IDs (full paths) to update")),
            ("updates", record().describe("Object of fields to merge into each file record")),
        ]),
        Ann::Idempotent,
        |c, a| async move {
            post_data(&c, "/api/v2/bulk-update-files", json!({"fileIds": a.value("file_ids"), "updatedObj": a.value("updates")})).await
        },
    );

    r.tool(
        "find_duplicates",
        "Start Tdarr's duplicate detection (POST /api/v2/find-duplicates). 'metadata' compares stream metadata and is fast; 'sha256' hashes file content and is accurate but slow — with sha256, hash_amount controls how much of each file is read. Runs asynchronously; stop it with stop_find_duplicates.",
        object(vec![
            ("threshold", number().min(0).describe("Similarity threshold above which two files count as duplicates")),
            ("count", int().min(1).describe("Minimum number of matching files to report a group")),
            ("detection_method", string_enum(&["metadata", "sha256"]).optional().describe("Detection method (default is the server's own default)")),
            ("hash_amount", string_enum(&["10MB", "100MB", "1GB", "10GB", "10%", "50%", "100%"]).optional().describe("How much of each file to hash, for detection_method 'sha256'")),
        ]),
        Ann::Write,
        |c, a| async move {
            let data = object_of(vec![
                ("threshold", a.value("threshold")),
                ("count", a.value("count")),
                ("detectionMethod", a.value("detection_method")),
                ("sha256HashAmount", a.value("hash_amount")),
            ]);
            post_data(&c, "/api/v2/find-duplicates", data).await
        },
    );

    r.tool(
        "stop_find_duplicates",
        "Stop a running duplicate detection pass (GET /api/v2/stop-dedupe).",
        object(vec![]),
        Ann::Idempotent,
        |c, _| async move { c.client.get("/api/v2/stop-dedupe").await },
    );

    if !allow {
        return;
    }

    r.tool(
        "set_staged_verdict",
        "Take action on an item staged for user approval (POST /api/v2/transcode-user-verdict) — accept, reject or otherwise resolve a transcode that is waiting on a decision.",
        object(vec![
            ("item", record().describe("The staged item record, as returned by query_table for the staged view")),
            ("verdict", string().describe("The verdict to apply, as used by the Tdarr staged-items UI")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/transcode-user-verdict", json!({"obj": a.value("item"), "verdict": a.req("verdict")})).await
        },
    );

    r.tool(
        "delete_file",
        "Delete one file from disk and remove it from the Tdarr database (POST /api/v2/delete-file). This deletes real media — confirm with the user first.",
        object(vec![("file_id", string().describe("File ID (full path), from search_files"))]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/delete-file", json!({"file": {"_id": a.req("file_id")}})).await },
    );

    r.tool(
        "bulk_delete_files",
        "Delete several files from disk and remove them from the Tdarr database (POST /api/v2/bulk-delete-files). This deletes real media — list the files for the user and confirm before calling.",
        object(vec![("file_ids", array(string()).min(1).describe("File IDs (full paths) to delete"))]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/bulk-delete-files", json!({"fileIds": a.value("file_ids")})).await },
    );

    r.tool(
        "delete_unhealthy_files",
        "Delete every file in the transcode-error table (table3) or the health-check-error table (table6) from disk (POST /api/v2/delete-unhealthy-files). This deletes real media in bulk — always list the affected files with query_table and confirm with the user first.",
        object(vec![("table", string_enum(&["table3", "table6"]).describe("table3 = files that failed to transcode, table6 = files that failed a health check"))]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/delete-unhealthy-files", json!({"table": a.req("table")})).await },
    );

    r.tool(
        "delete_cache_file",
        "Delete a leftover file from the Tdarr transcode cache (POST /api/v2/delete-cache-file). Use it to clear partial output from an interrupted worker.",
        object(vec![("file", string().describe("Full path of the cache file to delete"))]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/delete-cache-file", json!({"file": a.req("file")})).await },
    );
}
