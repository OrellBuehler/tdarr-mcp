import { API, c, post, res } from "../lib.mjs";

const s = (name) => `${API}/stats/${name}`;

export default [
  c("get_pie_stats", {}, [post(s("get-pies"), { pieStats: {} })], "no library"),
  c("get_pie_stats", { library_id: "lib1" }, [post(s("get-pies"), { pieStats: {} })]),
  c("get_pie_stats", { library_id: "" }, [post(s("get-pies"), {})], "empty library"),
  c("get_stream_stats", {}, [post(s("get-streams"), {})], "no library"),
  c("get_stream_stats", { library_id: "lib1" }, [post(s("get-streams"), { streams: [] })]),
  c("get_space_saved", {}, [post(s("get-space-saved"), { buckets: [] })], "no filters"),
  c(
    "get_space_saved",
    {
      timeframe: "Last30Days",
      library_id: "l",
      node_id: "n",
      worker_type: "transcodecpu",
      plugin_id: "p",
    },
    [post(s("get-space-saved"), { buckets: [] })],
    "all filters",
  ),
  c("get_space_saved", { timeframe: "Last30Days", node_id: "n1" }, [
    post(s("get-space-saved"), {}),
  ]),
  c("get_space_saved", { plugin_id: "p" }, [post(s("get-space-saved"), res(500, "boom"))], "error"),
  c("get_worker_verdict_history", {}, [post(s("get-worker-verdict-hist"), {})], "no filters"),
  c(
    "get_worker_verdict_history",
    { timeframe: "t", library_id: "l", node_id: "n", worker_type: "transcodegpu" },
    [post(s("get-worker-verdict-hist"), { buckets: [] })],
    "all filters",
  ),
  c("get_resource_history", {}, [post(s("get-res-hist"), {})], "no timeframe"),
  c("get_resource_history", { timeframe: "Last24Hours" }, [post(s("get-res-hist"), [1, 2, 3])]),
  c("get_worker_history", {}, [post(s("get-running-worker-hist"), {})], "no timeframe"),
  c("get_worker_history", { timeframe: "Last24Hours" }, [post(s("get-running-worker-hist"), [])]),
];
