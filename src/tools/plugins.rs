use crate::prelude::*;

pub fn register(r: &mut Registry) {
    r.tool(
        "search_plugins",
        "Search the classic plugins available to the server (POST /api/v2/search-plugins). Returns name, type, operation, description, version and source for each match — the source and ID are what manage_library_plugin needs.",
        object(vec![
            ("search", string().describe("Search string (empty to list everything)")),
            ("plugin_type", string().describe("Plugin type filter as used by the Tdarr plugin browser, e.g. 'Video' or 'Audio'")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/search-plugins", json!({"string": a.req("search"), "pluginType": a.req("plugin_type")})).await
        },
    );

    r.tool(
        "search_flow_plugins",
        "Search the flow plugins — the individual nodes available inside a Tdarr flow (POST /api/v2/search-flow-plugins).",
        object(vec![
            ("search", string().describe("Search string (empty to list everything)")),
            ("plugin_type", string().describe("Plugin type filter as used by the flow editor")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/search-flow-plugins", json!({"string": a.req("search"), "pluginType": a.req("plugin_type")})).await
        },
    );

    r.tool(
        "search_flow_templates",
        "Search the ready-made flow templates (POST /api/v2/search-flow-templates). Read one before designing a flow from scratch — the templates show how the official flows wire their nodes together.",
        object(vec![
            ("search", string().describe("Search string (empty to list everything)")),
            ("plugin_type", string().describe("Template type filter as used by the flow editor")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/search-flow-templates", json!({"string": a.req("search"), "pluginType": a.req("plugin_type")})).await
        },
    );

    r.tool(
        "read_plugin",
        "Read the source of a classic plugin (POST /api/v2/read-plugin-text). Read a Community plugin to understand what it does before adding it to a library, or a Local plugin before editing it.",
        object(vec![
            ("plugin_source", string().describe("Plugin source, 'Community' or 'Local'")),
            ("plugin_id", string().describe("Plugin ID, from search_plugins")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/read-plugin-text", json!({"pluginSource": a.req("plugin_source"), "pluginID": a.req("plugin_id")})).await
        },
    );

    r.tool(
        "verify_plugin",
        "Check whether a classic plugin exists on the server (POST /api/v2/verify-plugin). Returns a boolean — use it before adding a plugin to a library's stack.",
        object(vec![
            ("plugin_id", string().describe("Plugin ID")),
            ("community", boolean().describe("true to look in Community plugins, false for Local")),
        ]),
        Ann::Read,
        |c, a| async move {
            post_data(&c, "/api/v2/verify-plugin", json!({"pluginID": a.req("plugin_id"), "community": a.bool("community")})).await
        },
    );

    r.tool(
        "list_plugin_repo_versions",
        "List recent commits on the Tdarr plugin repo — SHA, date, message and author (POST /api/v2/plugin-repo-versions). Use it to see what changed upstream before pulling plugin updates.",
        object(vec![]),
        Ann::Read,
        |c, _| async move { post_empty(&c, "/api/v2/plugin-repo-versions").await },
    );

    if !r.ctx.allow_destructive {
        return;
    }

    r.tool(
        "save_plugin",
        "Write the source of a local classic plugin (POST /api/v2/save-plugin-text). Overwrites the whole file, so read_plugin first and send back the full modified source. Only edit Local plugins — Community plugins are overwritten on the next plugin update.",
        object(vec![
            ("plugin_source", string().describe("Plugin source, normally 'Local'")),
            ("plugin_id", string().describe("Plugin ID")),
            ("text", string().describe("Complete new plugin source")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/save-plugin-text", json!({"pluginSource": a.req("plugin_source"), "pluginID": a.req("plugin_id"), "text": a.req("text")})).await
        },
    );

    r.tool(
        "create_plugin",
        "Create a basic local classic plugin with Tdarr's plugin creator (POST /api/v2/create-plugin). The conditionals string is the plugin's matching logic; the action describes what to run when it matches. For anything beyond a simple condition/action pair, create it here and then refine the source with read_plugin and save_plugin.",
        object(vec![
            ("name", string().describe("Plugin name")),
            ("type", string().describe("Plugin type, e.g. 'Video' or 'Audio'")),
            ("operation", string().describe("Plugin operation, e.g. 'Transcode'")),
            ("description", string().describe("What the plugin does")),
            ("conditionals", string().describe("The plugin's matching conditions, as a string")),
            ("conditional_notes", string().optional().describe("Notes about the conditions (default empty)")),
            ("preset", string().describe("ffmpeg or HandBrake arguments to run")),
            ("container", string().describe("Output container, e.g. '.mkv'")),
            ("handbrake_mode", boolean().describe("Run the preset through HandBrake")),
            ("ffmpeg_mode", boolean().describe("Run the preset through ffmpeg")),
            ("process_file", union(vec![boolean(), string()]).describe("Whether a matching file should be processed")),
            ("info_log", string().describe("Message logged when the plugin runs")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/create-plugin", json!({
                "details": {
                    "Name": a.req("name"),
                    "Type": a.req("type"),
                    "Operation": a.req("operation"),
                    "Description": a.req("description"),
                },
                "conditionalsString": a.req("conditionals"),
                "conditionalNotes": a.str("conditional_notes").unwrap_or(""),
                "action": {
                    "preset": a.req("preset"),
                    "container": a.req("container"),
                    "handbrakeMode": a.bool("handbrake_mode"),
                    "ffmpegMode": a.bool("ffmpeg_mode"),
                    "processFile": a.value("process_file"),
                    "infoLog": a.req("info_log"),
                },
            })).await
        },
    );

    r.tool(
        "copy_community_plugin_to_local",
        "Copy a Community plugin into Local plugins so it can be edited without being overwritten by plugin updates (POST /api/v2/copy-community-to-local).",
        object(vec![
            ("plugin_id", string().describe("Plugin ID, from search_plugins")),
            ("force_overwrite", boolean().optional().describe("Overwrite an existing local copy (default false)")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/copy-community-to-local", json!({"pluginID": a.req("plugin_id"), "forceOverwrite": a.bool("force_overwrite").unwrap_or(false)})).await
        },
    );

    r.tool(
        "delete_plugin",
        "Delete a plugin from the server (POST /api/v2/delete-plugin). Deleting a plugin that a library's stack still references leaves that stack broken — check with list_libraries first.",
        object(vec![
            ("plugin_source", string().describe("Plugin source, 'Community' or 'Local'")),
            ("plugin_id", string().describe("Plugin ID")),
        ]),
        Ann::Destructive,
        |c, a| async move {
            post_data(&c, "/api/v2/delete-plugin", json!({"pluginSource": a.req("plugin_source"), "pluginID": a.req("plugin_id")})).await
        },
    );

    r.tool(
        "update_community_plugins",
        "Pull the latest Community plugins from the Tdarr plugin repo (POST /api/v2/update-plugins). This overwrites Community plugins; Local plugins are untouched.",
        object(vec![("force", boolean().optional().describe("Re-download even if the server thinks plugins are current (default false)"))]),
        Ann::Destructive,
        |c, a| async move { post_data(&c, "/api/v2/update-plugins", json!({"force": a.bool("force").unwrap_or(false)})).await },
    );

    r.tool(
        "sync_plugins_to_nodes",
        "Push the server's current plugins out to every connected node (POST /api/v2/sync-plugins). Run it after update_community_plugins or save_plugin so nodes execute the new code.",
        object(vec![]),
        Ann::Destructive,
        |c, _| async move { post_empty(&c, "/api/v2/sync-plugins").await },
    );
}
