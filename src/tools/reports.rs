use crate::prelude::*;

pub fn register(r: &mut Registry) {
    r.tool(
        "search_job_reports",
        "Search the job reports on the server by filename (POST /api/v2/search-job-reports). Returns the matching report filenames and their last-modified time; read one with get_job_report.",
        object(vec![("search", string().describe("Search terms matched against report filenames"))]),
        Ann::Read,
        |c, a| async move { post_data(&c, "/api/v2/search-job-reports", json!({"searchTerms": a.req("search")})).await },
    );

    r.tool(
        "get_job_report",
        "Get a job report by job ID (GET /api/v2/job-reports/{jobId}) — the full worker log for that job plus its metadata, including whether the job is still running. This is where the ffmpeg command line and its errors live, so read it first when a transcode fails.",
        object(vec![("job_id", string().describe("Job ID"))]),
        Ann::Read,
        |c, a| async move {
            c.client.get(&format!("/api/v2/job-reports/{}", encode_uri_component(a.req("job_id")))).await
        },
    );

    r.tool(
        "list_file_job_reports",
        "List every job report recorded for one file (POST /api/v2/list-footprintId-reports). The footprintId is on the file record from get_file, and identifies the file across renames and transcodes.",
        object(vec![("footprint_id", string().describe("File footprintId, from get_file"))]),
        Ann::Read,
        |c, a| async move { post_data(&c, "/api/v2/list-footprintId-reports", json!({"footprintId": a.req("footprint_id")})).await },
    );

    r.tool(
        "read_job_report_file",
        "Read one report file belonging to a job (POST /api/v2/read-job-file). Use it for the individual files listed by list_file_job_reports when a job produced more than one report.",
        object(vec![
            ("footprint_id", string().describe("File footprintId, from get_file")),
            ("job_id", string().describe("Job ID")),
            ("job_file_id", string().describe("Report file ID, from list_file_job_reports")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/read-job-file", json!({"footprintId": a.req("footprint_id"), "jobId": a.req("job_id"), "jobFileId": a.req("job_file_id")})).await
        },
    );

    if !r.ctx.allow_destructive {
        return;
    }

    r.tool(
        "delete_job_report",
        "Delete one job report from the database and from disk (POST /api/v2/delete-job-report).",
        object(vec![(
            "job_id",
            string().describe("Job ID of the report to delete"),
        )]),
        Ann::Destructive,
        |c, a| async move {
            post_data(
                &c,
                "/api/v2/delete-job-report",
                json!({"jobId": a.req("job_id")}),
            )
            .await
        },
    );

    r.tool(
        "delete_job_reports",
        "Delete job reports in bulk (POST /api/v2/delete-job-reports). With no filters this deletes every report — pass filters to narrow it, and confirm with the user first.",
        object(vec![("filters", filter_list().optional().describe("Filters selecting which reports to delete; omit to delete all of them"))]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/delete-job-reports", json!({"filters": a.value("filters").unwrap_or(json!([]))})).await
        },
    );
}
