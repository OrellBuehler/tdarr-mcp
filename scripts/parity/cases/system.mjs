import { API, c, get, json, post, raw, res } from "../lib.mjs";

const log = Array.from({ length: 150 }, (_, i) => `line ${i + 1}`).join("\n");
const status = `${API}/status`;
const sync = (path, body = { ok: true }) => [post(path, body)];

export default [
  c("get_status", {}, [
    get(status, { version: "2.45.01", uptime: 42, nested: { a: [1, 2.5, null] } }),
  ]),
  c(
    "get_status",
    {},
    [
      get(
        status,
        json(
          '{"b":1,"2":"two","1":"one","a":{"10":1,"9":2,"x":3},"01":0,"4294967295":1,"4294967294":2}',
        ),
      ),
    ],
    "integer-like keys are ordered first",
  ),
  c("get_status", {}, [get(status, json('{"a":1,"a":2,"b":3}'))], "duplicate keys"),
  c(
    "get_status",
    {},
    [
      get(
        status,
        json(
          '{"a":1.0,"b":1e3,"c":-0,"d":0.1,"e":1e-7,"f":123456789012,"g":[1.50,2.0],"h":1E2,"i":-1.5e-3,"j":0.30000000000000004,"k":100000000000000000000,"l":1e21}',
        ),
      ),
    ],
    "number formatting",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, '{"a":1.0,"b":1e3,"c":-0}', { type: "application/json" }))],
    "raw json body",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, "{not json", { type: "application/json" }))],
    "invalid json falls back to text",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, '{"a":1}', { type: "text/plain" }))],
    "json body with text content type stays text",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, '{"a":1}', { type: "application/json; charset=utf-8" }))],
    "json with charset",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, '{"a":1}', { type: "Application/JSON" }))],
    "content type match is case sensitive",
  ),
  c("get_status", {}, [get(status, res(200, "null", { type: "application/json" }))], "json null"),
  c(
    "get_status",
    {},
    [get(status, res(200, "true", { type: "application/json" }))],
    "json boolean",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, '"quoted"', { type: "application/json" }))],
    "json string",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, "[]", { type: "application/json" }))],
    "json empty array",
  ),
  c("get_status", {}, [get(status, "plain text ok")], "text body"),
  c("get_status", {}, [get(status, "")], "empty body"),
  c(
    "get_status",
    {},
    [get(status, res(200, "", { type: "application/json" }))],
    "empty body with json type",
  ),
  c("get_status", {}, [get(status, res(204, ""))], "204"),
  c("get_status", {}, [get(status, res(200, "﻿bom text"))], "byte order mark"),
  c(
    "get_status",
    {},
    [get(status, res(200, '﻿{"a":1}', { type: "application/json" }))],
    "byte order mark before json",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, 'unicode ä中 😀   \u007f \u0001 "q" \\ /'))],
    "unicode text",
  ),
  c(
    "get_status",
    {},
    [get(status, { s: 'unicode ä中 😀   \u007f \u0001 "q" \\ / \n\t' })],
    "unicode in json",
  ),
  c(
    "get_status",
    {},
    [get(status, res(200, "x", { bytes: Buffer.from([0x66, 0xff, 0xfe, 0x6f, 0xe4, 0xb8]) }))],
    "invalid utf-8",
  ),
  c(
    "get_status",
    {},
    [get(status, json(`${"[".repeat(300)}1${"]".repeat(300)}`))],
    "deeply nested json",
  ),
  c(
    "get_status",
    {},
    [
      get(
        status,
        json(
          JSON.stringify({
            big: "x".repeat(3_000_000),
            list: Array.from({ length: 20000 }, (_, i) => ({ i, f: i / 7 })),
          }),
        ),
      ),
    ],
    "large body",
  ),
  c(
    "get_status",
    {},
    [get(status, json('{"ok":"\\u00e4\\ud83d\\ude00 \\u0001 \\u007f \\u2028"}'))],
    "escaped unicode",
  ),
  {
    ...c("get_status", {}, [get(status, json('{"lone":"\\ud800"}'))], "lone surrogate escape"),
    known: true,
  },
  c("get_status", {}, [get(status, res(403, "invalid api key"))], "403"),
  c("get_status", {}, [get(status, res(401, { error: "unauthorized" }))], "401 json"),
  c("get_status", {}, [get(status, res(500, ""))], "500 empty body"),
  c("get_status", {}, [get(status, res(404, "nope"))], "404"),
  c("get_status", {}, [get(status, res(418, "teapot"))], "418"),
  c("get_status", {}, [get(status, res(503, "busy"))], "503"),
  c(
    "get_status",
    {},
    [get(status, res(400, "bad", { type: "application/json" }))],
    "400 with json type",
  ),
  c(
    "get_status",
    {},
    [
      get(status, res(302, "", { headers: { Location: "/elsewhere" } })),
      get("/elsewhere", { ok: true }),
    ],
    "redirect is refused",
  ),
  c(
    "get_status",
    {},
    [get(status, res(301, "moved", { headers: { Location: "/elsewhere" } }))],
    "301 redirect is refused",
  ),
  c(
    "get_status",
    {},
    [get(status, res(307, "", { headers: { Location: "/elsewhere" } }))],
    "307 redirect is refused",
  ),
  c("get_status", {}, [get(status, res(304, ""))], "304 without location"),
  c("get_status", {}, [get(status, res(300, "multiple"))], "300 without location"),
  c(
    "get_status",
    {},
    [get(status, { destroy: true, status: 200, body: "" })],
    "connection dropped",
  ),
  c("get_status", {}, [], "no fixture"),
  c("get_server_time", {}, [post(`${API}/get-time-now`, 1700000000000)]),
  c(
    "get_server_time",
    {},
    [post(`${API}/get-time-now`, res(200, "1700000000000", { type: "application/json" }))],
    "numeric json body",
  ),
  c("get_server_log", {}, [get(`${API}/get-server-log`, log)], "default 100 lines"),
  c("get_server_log", { lines: 3 }, [get(`${API}/get-server-log`, "a\nb\nc\nd\ne")]),
  c(
    "get_server_log",
    { lines: 9007199254740991 },
    [get(`${API}/get-server-log`, "a\nb")],
    "largest safe integer",
  ),
  raw(
    "get_server_log",
    '{"lines":2.0}',
    [get(`${API}/get-server-log`, "a\nb\nc")],
    "float spelling of an integer",
  ),
  raw(
    "get_server_log",
    '{"lines":1e0}',
    [get(`${API}/get-server-log`, "a\nb\nc")],
    "exponent spelling of an integer",
  ),
  c(
    "get_server_log",
    { lines: 0 },
    [get(`${API}/get-server-log`, "a\nb\nc")],
    "zero returns everything",
  ),
  c(
    "get_server_log",
    { lines: 10 },
    [get(`${API}/get-server-log`, "a\nb")],
    "more lines than exist",
  ),
  c(
    "get_server_log",
    { lines: 2 },
    [get(`${API}/get-server-log`, "a\nb\nc\n")],
    "trailing newline",
  ),
  c("get_server_log", { lines: 1 }, [get(`${API}/get-server-log`, "")], "empty log"),
  c(
    "get_server_log",
    { lines: 2 },
    [get(`${API}/get-server-log`, res(200, '{"log":"x"}', { type: "application/json" }))],
    "json content type is still text",
  ),
  c("get_server_log", {}, [get(`${API}/get-server-log`, res(500, "boom"))], "error"),
  c("get_resource_stats", {}, sync(`${API}/get-res-stats`, { os: { cpuPerc: "12" } })),
  c("get_resource_stats", {}, sync(`${API}/get-res-stats`, res(500, "boom")), "error"),
  c("get_db_statuses", {}, sync(`${API}/get-db-statuses`)),
  c("get_process_info", {}, sync(`${API}/get-process-info`, [{ pid: 1 }])),
  c("get_performance_stats", {}, sync(`${API}/performance-stats`)),
  c("check_for_update", {}, sync(`${API}/updater/check`, { newVersionAvailable: false })),
  c("check_for_update", { download_update: true }, sync(`${API}/updater/check`), "download"),
  c("check_for_update", { apply_update: true }, sync(`${API}/updater/check`), "apply"),
  c(
    "check_for_update",
    { download_update: true, apply_update: true, reset_updater: true },
    sync(`${API}/updater/check`),
    "all flags",
  ),
  c(
    "check_for_update",
    { download_update: false, apply_update: false, reset_updater: true },
    sync(`${API}/updater/check`),
    "reset only",
  ),
  c("get_package_index", {}, sync(`${API}/updater/package-index`)),
  c("relaunch_server", {}, sync(`${API}/updater/relaunch`, "relaunching")),
  c("restart_server", {}, sync(`${API}/restart-server`, "ok")),
  c("restart_ui", {}, [get(`${API}/restart-ui`, "ok")]),
  c("restart_ui", {}, [get(`${API}/restart-ui`, res(500, "boom"))], "error"),
  c(
    "run_help_command",
    { mode: "ffmpeg", text: "-encoders" },
    sync(`${API}/run-help-command`, "V..... libx265"),
  ),
  c(
    "run_help_command",
    { mode: "handbrake", text: '-h "quoted" ä' },
    sync(`${API}/run-help-command`, "x"),
    "special characters",
  ),
];
