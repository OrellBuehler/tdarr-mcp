import { createServer } from "node:http";

const matches = (route, method, path) =>
  route.method === method &&
  (route.path instanceof RegExp ? route.path.test(path) : route.path === path);

export async function startMock() {
  let routes = [];
  let log = [];

  const server = createServer((req, reply) => {
    const chunks = [];
    req.on("data", (d) => chunks.push(d));
    req.on("end", () => {
      const body = Buffer.concat(chunks);
      const url = new URL(req.url, "http://mock");
      log.push({
        method: req.method,
        url: url.pathname + url.search,
        apiKey: req.headers["x-api-key"],
        accept: req.headers.accept,
        contentType: req.headers["content-type"],
        body: body.toString("utf8"),
      });

      const route = routes.find((r) => matches(r, req.method, url.pathname));
      let response = route
        ? route.response
        : { status: 404, body: { error: `no fixture for ${req.method} ${url.pathname}` } };
      if (Array.isArray(response)) {
        route.hits = (route.hits ?? 0) + 1;
        response = response[Math.min(route.hits, response.length) - 1];
      }
      const envelope =
        response && typeof response === "object" && "status" in response && "body" in response
          ? response
          : { status: 200, body: response };
      if (envelope.destroy) return req.socket.destroy();
      const payload = envelope.body;
      const isText = typeof payload === "string";
      const text =
        payload === undefined || payload === "" ? "" : isText ? payload : JSON.stringify(payload);
      const headers = { ...(envelope.headers ?? {}) };
      if (text && !headers["Content-Type"])
        headers["Content-Type"] =
          envelope.type ?? (isText ? "text/plain; charset=utf-8" : "application/json");
      reply.writeHead(envelope.status, headers);
      reply.end(envelope.bytes ?? text);
    });
  });

  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const origin = `http://127.0.0.1:${server.address().port}`;

  return {
    origin,
    setCase(next) {
      routes = next.map((r) => ({ ...r, hits: 0 }));
      log = [];
    },
    take() {
      const out = log;
      log = [];
      return out;
    },
    close: () => new Promise((resolve) => server.close(resolve)),
  };
}
