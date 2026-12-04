import { API, CRUD, c, post, res } from "../lib.mjs";

const flows = [
  {
    _id: "f1",
    name: "Remux",
    description: "d",
    flowPlugins: [1, 2, 3],
    flowEdges: [1, 2],
    graph: {},
  },
  { _id: "f2", flowPlugins: "x" },
  { _id: null },
  "text",
];

export default [
  c("search_plugins", { search: "hevc", plugin_type: "Video" }, [
    post(`${API}/search-plugins`, [[{ Name: "Tdarr_Plugin_x" }], ""]),
  ]),
  c(
    "search_plugins",
    { search: "", plugin_type: "" },
    [post(`${API}/search-plugins`, [])],
    "empty strings",
  ),
  c("search_flow_plugins", { search: "", plugin_type: "any" }, [
    post(`${API}/search-flow-plugins`, []),
  ]),
  c("search_flow_templates", { search: "x", plugin_type: "any" }, [
    post(`${API}/search-flow-templates`, []),
  ]),
  c("read_plugin", { plugin_source: "Local", plugin_id: "p" }, [
    post(`${API}/read-plugin-text`, ["module.exports = {}", true]),
  ]),
  c("verify_plugin", { plugin_id: "p", community: true }, [post(`${API}/verify-plugin`, true)]),
  c(
    "verify_plugin",
    { plugin_id: "p", community: false },
    [post(`${API}/verify-plugin`, res(404, "no"))],
    "error",
  ),
  c("list_plugin_repo_versions", {}, [post(`${API}/plugin-repo-versions`, [{ sha: "a" }])]),
  c("save_plugin", { plugin_source: "Local", plugin_id: "p", text: 'code\n"x" ä' }, [
    post(`${API}/save-plugin-text`, [true]),
  ]),
  c(
    "create_plugin",
    {
      name: "My Plugin",
      type: "Video",
      operation: "Transcode",
      description: "does a thing",
      conditionals: "file.video_codec_name === 'h264'",
      preset: "-c:v hevc",
      container: ".mkv",
      handbrake_mode: false,
      ffmpeg_mode: true,
      process_file: true,
      info_log: "transcoding",
    },
    [post(`${API}/create-plugin`, true)],
  ),
  c(
    "create_plugin",
    {
      name: "n",
      type: "t",
      operation: "o",
      description: "d",
      conditionals: "c",
      conditional_notes: "notes",
      preset: "p",
      container: ".mp4",
      handbrake_mode: true,
      ffmpeg_mode: false,
      process_file: "true",
      info_log: "i",
    },
    [post(`${API}/create-plugin`, true)],
    "string process_file and notes",
  ),
  c("copy_community_plugin_to_local", { plugin_id: "p" }, [
    post(`${API}/copy-community-to-local`, [true]),
  ]),
  c(
    "copy_community_plugin_to_local",
    { plugin_id: "p", force_overwrite: true },
    [post(`${API}/copy-community-to-local`, [true])],
    "force",
  ),
  c("delete_plugin", { plugin_source: "Local", plugin_id: "p" }, [
    post(`${API}/delete-plugin`, [true]),
  ]),
  c("update_community_plugins", {}, [post(`${API}/update-plugins`, "ok")]),
  c("update_community_plugins", { force: true }, [post(`${API}/update-plugins`, "ok")], "force"),
  c("sync_plugins_to_nodes", {}, [post(`${API}/sync-plugins`, "ok")]),
  c("sync_plugins_to_nodes", {}, [post(`${API}/sync-plugins`, "")], "empty body"),
  c("list_flows", {}, [post(CRUD, flows)]),
  c("list_flows", { detailed: true }, [post(CRUD, flows)], "detailed"),
  c("list_flows", {}, [post(CRUD, { array: flows })], "page object"),
  c("list_flows", {}, [post(CRUD, [null])], "null item"),
  c("get_flow", { flow_id: "f1" }, [post(CRUD, { _id: "f1", flowPlugins: [{ pluginId: "x" }] })]),
];
