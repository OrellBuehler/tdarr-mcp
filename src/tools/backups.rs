use crate::prelude::*;

pub fn register(r: &mut Registry) {
    r.tool(
        "list_backups",
        "List the Tdarr database backups on the server with their name, size and date (POST /api/v2/get-backups).",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-backups").await },
    );

    r.tool(
        "create_backup",
        "Create a backup of the Tdarr database (POST /api/v2/create-backup). Runs asynchronously — poll get_backup_status for progress. Take one before any bulk change to libraries or files.",
        object(vec![]),
        Ann::Write,
        |c, _| async move { post_empty(&c, "/api/v2/create-backup").await },
    );

    r.tool(
        "get_backup_status",
        "Get the status of a backup in progress (POST /api/v2/get-backup-status).",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/get-backup-status").await },
    );

    r.tool(
        "reset_backup_status",
        "Reset a stuck backup status (POST /api/v2/reset-backup-status). Use it when get_backup_status keeps reporting a backup that is no longer running.",
        object(vec![]),
        Ann::Idempotent,
        |c, _| async move { post_empty(&c, "/api/v2/reset-backup-status").await },
    );

    if !r.ctx.allow_destructive {
        return;
    }

    r.tool(
        "delete_backup",
        "Delete a Tdarr database backup (POST /api/v2/delete-backup).",
        object(vec![(
            "name",
            string().describe("Backup name, from list_backups"),
        )]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/delete-backup", json!({"name": a.req("name")})).await
        },
    );
}
