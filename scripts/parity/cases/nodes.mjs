import { API, c, get, json, post, raw, res } from "../lib.mjs";

const nodes = {
  n1: {
    _id: "n1",
    nodeName: "basement",
    nodePaused: false,
    nodeVersion: "2.45",
    remoteAddress: "10.0.0.2",
    priority: 2,
    workers: { w1: {}, w2: {} },
    workerLimits: { transcodecpu: 2 },
    resStats: { cpu: 5 },
    config: { secret: "hidden" },
  },
  n2: { _id: "n2", workers: "abc" },
  n3: { _id: "n3", workers: null, nodeName: null },
  n4: { _id: "n4", workers: [1, 2, 3] },
  n5: "string node",
  n6: 5,
  n7: [],
};
const nodesJson = JSON.stringify(nodes).replace("{", '{"7":{"_id":"seven"},"3":{"_id":"three"},');
const ready = `${API}/nodes/ready`;

export default [
  c("list_nodes", {}, [get(`${API}/get-nodes`, nodes)]),
  c("list_nodes", {}, [get(`${API}/get-nodes`, json(nodesJson))], "numeric node ids"),
  c(
    "list_nodes",
    { detailed: true },
    [get(`${API}/get-nodes`, json(nodesJson))],
    "numeric node ids detailed",
  ),
  c("list_nodes", { detailed: true }, [get(`${API}/get-nodes`, nodes)], "detailed"),
  c("list_nodes", { detailed: false }, [get(`${API}/get-nodes`, nodes)], "detailed false"),
  c(
    "list_nodes",
    {},
    [get(`${API}/get-nodes`, [{ _id: "a", workers: {} }, { _id: "b" }])],
    "array of nodes",
  ),
  c("list_nodes", {}, [get(`${API}/get-nodes`, { x: null })], "null node"),
  c("list_nodes", {}, [get(`${API}/get-nodes`, "not json")], "text response"),
  c(
    "list_nodes",
    {},
    [get(`${API}/get-nodes`, res(200, "null", { type: "application/json" }))],
    "null response",
  ),
  c(
    "list_nodes",
    {},
    [get(`${API}/get-nodes`, res(200, "0", { type: "application/json" }))],
    "zero response",
  ),
  c(
    "list_nodes",
    {},
    [get(`${API}/get-nodes`, res(200, "42", { type: "application/json" }))],
    "number response",
  ),
  c("list_nodes", {}, [get(`${API}/get-nodes`, {})], "empty"),
  c("list_nodes", {}, [get(`${API}/get-nodes`, res(500, "boom"))], "error"),
  c(
    "get_node_log",
    { node_id: "n1" },
    [post(`${API}/get-node-log`, Array.from({ length: 120 }, (_, i) => `l${i}`).join("\n"))],
    "default lines",
  ),
  c("get_node_log", { node_id: "n1", lines: 2 }, [post(`${API}/get-node-log`, "a\nb\nc")]),
  c("get_node_log", { node_id: "n1", lines: 0 }, [post(`${API}/get-node-log`, "a\nb\nc")], "zero"),
  c(
    "get_node_log",
    { node_id: "n1", lines: 1 },
    [post(`${API}/get-node-log`, { log: "a\nb" })],
    "json response is not tailed",
  ),
  c(
    "get_node_log",
    { node_id: "n1", lines: 1 },
    [post(`${API}/get-node-log`, res(200, '"a\\nb\\nc"', { type: "application/json" }))],
    "json string is tailed",
  ),
  c("get_node_log", { node_id: "n1" }, [post(`${API}/get-node-log`, res(404, "no node"))], "error"),
  c("get_dispatch_readiness", {}, [get(ready, { ready: true, reasons: [] })]),
  c("get_dispatch_readiness", { number_of_nodes: 2 }, [
    get(ready, { ready: false, reasons: ["x"] }),
  ]),
  c(
    "get_dispatch_readiness",
    { number_of_nodes: 9007199254740991 },
    [get(ready, { ready: true })],
    "largest safe integer",
  ),
  raw(
    "get_dispatch_readiness",
    '{"number_of_nodes":3.0}',
    [get(ready, { ready: true })],
    "float spelling of an integer",
  ),
  c("get_dispatch_readiness", { number_of_nodes: 0 }, [get(ready, { ready: true })], "zero"),
  c("update_node", { node_id: "n1", node_updates: { nodePaused: true } }, [
    post(`${API}/update-node`, "ok"),
  ]),
  raw(
    "update_node",
    '{"node_id":"n1","node_updates":{"b":1,"2":"x","1":{"3":1,"z":[1,2.5,null],"0":0}}}',
    [post(`${API}/update-node`, "ok")],
    "key order and nesting",
  ),
  raw(
    "update_node",
    '{"node_updates":{"a":1},"node_id":"n1"}',
    [post(`${API}/update-node`, "ok")],
    "argument order",
  ),
  raw(
    "update_node",
    '{"node_id":"n1","node_updates":{"n":1.0,"m":1e3,"big":12345678901234567890,"tiny":1e-7,"neg":-0,"f":0.30000000000000004}}',
    [post(`${API}/update-node`, "ok")],
    "raw numbers",
  ),
  c(
    "update_node",
    { node_id: "n1", node_updates: {} },
    [post(`${API}/update-node`, "ok")],
    "empty updates",
  ),
  c(
    "update_node",
    { node_id: "n1", node_updates: { n: 1.0, m: 1e21, k: 0.1, big: 12345678901234, neg: -5 } },
    [post(`${API}/update-node`, "ok")],
    "numbers",
  ),
  c(
    "update_node",
    { node_id: "n1", node_updates: { s: 'ä 😀   \u007f \u0001 "q"' } },
    [post(`${API}/update-node`, "ok")],
    "string escapes",
  ),
  c("alter_worker_limit", { node_id: "n1", process: "increase", worker_type: "transcodegpu" }, [
    post(`${API}/alter-worker-limit`, "ok"),
  ]),
  c(
    "alter_worker_limit",
    { node_id: "n1", process: "decrease", worker_type: "healthcheckcpu" },
    [post(`${API}/alter-worker-limit`, res(500, "x"))],
    "error",
  ),
  c("cancel_worker_item", { node_id: "n1", worker_id: "w1", cause: "stuck" }, [
    post(`${API}/cancel-worker-item`, "ok"),
  ]),
  c("kill_worker", { node_id: "n1", worker_id: "w1" }, [post(`${API}/kill-worker`, "ok")]),
  c("restart_node", { node_id: "n1" }, [post(`${API}/restart-node`, "ok")]),
  c("disconnect_node", { node_id: "n1" }, [post(`${API}/disconnect-node`, "ok")]),
  c("disconnect_node", { node_id: "n/1 ä" }, [post(`${API}/disconnect-node`, "ok")], "special id"),
];
