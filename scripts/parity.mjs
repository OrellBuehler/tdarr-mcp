#!/usr/bin/env node
import { existsSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { startMock } from "./parity/mock.mjs";
import { Rpc } from "./parity/rpc.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const flag = (name) => args.includes(name);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : fallback;
};

if (flag("--help")) {
  console.log(`usage: node scripts/parity.mjs [--rust <binary>] [--only <substring>] [--verbose]
  --rust     Rust binary (default: target/release/tdarr-mcp, else target/debug/tdarr-mcp)
  --only     only tools whose name or case file contains the substring
  --verbose  print every difference in full`);
  process.exit(0);
}

const rustBinary =
  option("--rust") ??
  ["target/release/tdarr-mcp", "target/debug/tdarr-mcp"].map((p) => join(root, p)).find(existsSync);
const nodeEntry = join(root, "dist/index.js");
const only = option("--only");
const verbose = flag("--verbose");

if (!rustBinary || !existsSync(rustBinary)) {
  console.error("Rust binary not found: run `cargo build --release` or pass --rust");
  process.exit(2);
}
if (!existsSync(nodeEntry)) {
  console.error("dist/index.js not found: run `npm run build` first");
  process.exit(2);
}

const MODES = {
  read: {},
  all: { TDARR_ALLOW_DESTRUCTIVE: "true" },
};

const API_KEY = "tapi_parity";

const canon = (value, key) => {
  if (Array.isArray(value)) return value.map((v) => canon(v));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.keys(value)
        .sort()
        .map((k) => [k, canon(value[k], k)]),
    );
  }
  return value;
};
const same = (a, b) => JSON.stringify(canon(a)) === JSON.stringify(canon(b));
const exact = (a, b) => JSON.stringify(a) === JSON.stringify(b);

const firstDiff = (a, b, path = "") => {
  if (JSON.stringify(a) === JSON.stringify(b)) return null;
  if (
    a &&
    b &&
    typeof a === "object" &&
    typeof b === "object" &&
    Array.isArray(a) === Array.isArray(b)
  ) {
    for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) {
      const d = firstDiff(a[k], b[k], `${path}/${k}`);
      if (d) return d;
    }
  }
  return `${path || "/"}: node=${JSON.stringify(a)} rust=${JSON.stringify(b)}`;
};

const baseEnv = (mock, extra = {}) => ({
  PATH: process.env.PATH,
  HOME: process.env.HOME,
  TDARR_URL: mock.origin,
  TDARR_API_KEY: API_KEY,
  ...extra,
});

const spawnRpc = (kind, env) =>
  kind === "node" ? new Rpc(process.execPath, [nodeEntry], env) : new Rpc(rustBinary, [], env);

async function startSide(kind, mode, envExtra = {}) {
  const mock = await startMock();
  const rpc = spawnRpc(kind, baseEnv(mock, { ...MODES[mode], ...envExtra }));
  const init = await rpc.initialize();
  const listed = await rpc.request("tools/list");
  return { kind, mode, mock, rpc, init, tools: listed.result?.tools ?? [] };
}

async function stopSide(side) {
  await side.rpc.close();
  await side.mock.close();
}

async function call(side, tool, toolArgs, routes = [], rawArgs) {
  side.mock.setCase(routes);
  const params = toolArgs === undefined ? { name: tool } : { name: tool, arguments: toolArgs };
  const message =
    rawArgs === undefined
      ? await side.rpc.request("tools/call", params)
      : await side.rpc.request(
          "tools/call",
          undefined,
          20000,
          `{"name":${JSON.stringify(tool)},"arguments":${rawArgs}}`,
        );
  const log = side.mock.take();
  return { message, log };
}

const strip = ({ id, jsonrpc, ...rest }) => rest;

function compareCalls(a, b) {
  const problems = [];
  const x = strip(a.message);
  const y = strip(b.message);
  if (!exact(x, y)) problems.push(`response: ${firstDiff(x, y)}`);
  if (!exact(a.log, b.log)) problems.push(`upstream requests: ${firstDiff(a.log, b.log)}`);
  return { ok: problems.length === 0, problems };
}

function badArguments(schema) {
  const out = [{ label: "empty", value: {} }];
  for (const [name, prop] of Object.entries(schema.properties ?? {})) {
    const bad = [["null", null]];
    const t = prop.type;
    if (prop.enum) bad.push(["enum", "__bad__"], ["enum-type", 5]);
    if (prop.anyOf) bad.push(["union", 5], ["union-array", []]);
    if (t === "string") {
      bad.push(["type", 123]);
      if (prop.minLength >= 1) bad.push(["minLength", ""]);
      if (prop.maxLength != null && prop.maxLength < 5000)
        bad.push(["maxLength", "x".repeat(prop.maxLength + 1)]);
    } else if (t === "integer" || t === "number") {
      bad.push(["type", "x"]);
      if (t === "integer") bad.push(["int", 1.5], ["huge", 1e20], ["neg-huge", -1e20]);
      if (prop.minimum != null && prop.minimum > -1e15) bad.push(["minimum", prop.minimum - 1]);
      if (prop.maximum != null && prop.maximum < 1e15) bad.push(["maximum", prop.maximum + 1]);
      if (prop.exclusiveMinimum != null) bad.push(["exclusiveMinimum", prop.exclusiveMinimum]);
      if (prop.exclusiveMaximum != null) bad.push(["exclusiveMaximum", prop.exclusiveMaximum]);
    } else if (t === "boolean") bad.push(["type", "x"], ["number", 1]);
    else if (t === "array") {
      bad.push(["type", "x"]);
      if (prop.minItems >= 1) bad.push(["minItems", []]);
      if (prop.items?.type === "string") bad.push(["item", [1]], ["item-mixed", ["a", 2]]);
      if (prop.items?.type === "object") {
        bad.push(["item", [{}]], ["item-type", ["x"]]);
        for (const [inner, innerProp] of Object.entries(prop.items.properties ?? {}))
          bad.push([`item.${inner}`, [{ [inner]: innerProp.type === "string" ? 1 : "x" }]]);
      }
    } else if (t === "object") bad.push(["type", 5], ["array", []], ["string", "x"]);
    for (const [label, value] of bad)
      out.push({ label: `${name}:${label}`, value: { [name]: value } });
  }
  out.push({ label: "not-an-object-array", value: [], known: true });
  return out;
}

const pad = (s, n) => String(s).padEnd(n);
const failures = [];
const known = [];
const fail = (where, detail) => failures.push({ where, detail });

async function main() {
  const caseDir = join(root, "scripts/parity/cases");
  const cases = [];
  for (const file of readdirSync(caseDir)
    .filter((f) => f.endsWith(".mjs"))
    .sort()) {
    const loaded = (await import(pathToFileURL(join(caseDir, file)))).default;
    for (const item of loaded) cases.push({ ...item, file });
  }

  const sides = {};
  const modeSummary = [];
  for (const mode of Object.keys(MODES)) {
    sides[mode] = { node: await startSide("node", mode), rust: await startSide("rust", mode) };
  }

  const stripVersion = (r) => ({ ...r, serverInfo: { ...r.serverInfo, version: "<ignored>" } });
  for (const mode of Object.keys(MODES)) {
    const a = sides[mode].node.init.result;
    const b = sides[mode].rust.init.result;
    if (!exact(stripVersion(a), stripVersion(b)))
      fail(`initialize[${mode}]`, firstDiff(stripVersion(a), stripVersion(b)));
  }

  const dropExecution = (tool) => {
    const { execution, ...rest } = tool;
    return rest;
  };
  const rows = new Map();
  const row = (name) => {
    if (!rows.has(name)) rows.set(name, { name, modes: {} });
    return rows.get(name);
  };

  for (const mode of Object.keys(MODES)) {
    const nodeTools = sides[mode].node.tools.map(dropExecution);
    const rustTools = sides[mode].rust.tools.map(dropExecution);
    const nodeNames = nodeTools.map((t) => t.name);
    const rustNames = rustTools.map((t) => t.name);
    if (!exact(nodeNames, rustNames))
      fail(`tools/list[${mode}] names`, firstDiff(nodeNames, rustNames));
    let identical = 0;
    for (const tool of nodeTools) {
      const other = rustTools.find((x) => x.name === tool.name);
      const r = row(tool.name);
      r.modes[mode] = { listed: true, rust: Boolean(other) };
      if (!other) continue;
      const parts = {
        description: exact(tool.description, other.description),
        annotations: exact(canon(tool.annotations), canon(other.annotations)),
        schema: exact(tool.inputSchema, other.inputSchema),
      };
      const extraKeys = Object.keys(other).filter((k) => !(k in tool));
      const missingKeys = Object.keys(tool).filter((k) => !(k in other));
      Object.assign(r.modes[mode], parts);
      if (!parts.description)
        fail(`${tool.name} description [${mode}]`, firstDiff(tool.description, other.description));
      if (!parts.annotations)
        fail(`${tool.name} annotations [${mode}]`, firstDiff(tool.annotations, other.annotations));
      if (!parts.schema)
        fail(`${tool.name} schema [${mode}]`, firstDiff(tool.inputSchema, other.inputSchema));
      if (extraKeys.length || missingKeys.length)
        fail(
          `${tool.name} fields [${mode}]`,
          `extra in Rust: ${extraKeys}, missing in Rust: ${missingKeys}`,
        );
      if (
        parts.description &&
        parts.annotations &&
        parts.schema &&
        !extraKeys.length &&
        !missingKeys.length
      )
        identical++;
    }
    modeSummary.push({ mode, node: nodeNames.length, rust: rustNames.length, identical });
  }

  const selected = (name, file = "") => !only || name.includes(only) || file.includes(only);
  const seenExtra = new Set();

  for (const mode of Object.keys(MODES)) {
    const n = sides[mode].node;
    const r = sides[mode].rust;
    const rustNames = new Set(r.tools.map((t) => t.name));

    for (const t of n.tools) {
      if (!selected(t.name)) continue;
      const rowMode = row(t.name).modes[mode];
      let ok = 0;
      let total = 0;
      const variants = badArguments(t.inputSchema);
      variants.push({ label: "no arguments", value: undefined });
      for (const bad of variants) {
        total++;
        const a = await call(n, t.name, bad.value);
        const b = await call(r, t.name, bad.value);
        const result = compareCalls(a, b);
        if (result.ok) ok++;
        else if (bad.known) {
          total--;
          known.push({
            where: `${t.name} validation [${bad.label}] [${mode}]`,
            detail: result.problems.join("; "),
          });
        } else fail(`${t.name} validation [${bad.label}] [${mode}]`, result.problems.join("; "));
      }
      rowMode.validation = `${ok}/${total}`;
    }

    for (const item of cases) {
      if (!selected(item.tool, item.file)) continue;
      const label = `${item.tool}${item.label ? ` (${item.label})` : ""}`;
      const rowMode =
        row(item.tool).modes[mode] ?? (row(item.tool).modes[mode] = { listed: false });
      rowMode.calls ??= { ok: 0, total: 0 };
      if (rowMode.listed && !rustNames.has(item.tool)) continue;
      rowMode.calls.total++;
      const a = await call(n, item.tool, item.args, item.routes, item.rawArgs);
      const b = await call(r, item.tool, item.args, item.routes, item.rawArgs);
      const result = compareCalls(a, b);
      if (result.ok) rowMode.calls.ok++;
      else if (item.known) {
        rowMode.calls.total--;
        known.push({ where: `${label} call [${mode}]`, detail: result.problems.join("; ") });
      } else fail(`${label} call [${mode}]`, result.problems.join("; "));

      if (item.args && !seenExtra.has(`${mode}:${item.tool}`)) {
        seenExtra.add(`${mode}:${item.tool}`);
        const extraArgs = { ...item.args, zz_extra: 1 };
        const x = await call(n, item.tool, extraArgs, item.routes);
        const y = await call(r, item.tool, extraArgs, item.routes);
        const extra = compareCalls(x, y);
        rowMode.calls.total++;
        if (extra.ok) rowMode.calls.ok++;
        else fail(`${label} call with unknown argument [${mode}]`, extra.problems.join("; "));
      }
    }
  }

  const startup = {
    node: sides.all.node.rpc.startupMs,
    rust: sides.all.rust.rpc.startupMs,
  };
  for (const mode of Object.keys(MODES))
    for (const kind of ["node", "rust"]) await stopSide(sides[mode][kind]);

  const startupChecks = await runStartupChecks();
  report({ rows, modeSummary, startup, startupChecks });
}

async function runVariant(label, envFor, { withMock = true, probe = true } = {}) {
  const outcome = {};
  for (const kind of ["node", "rust"]) {
    const mock = await startMock();
    const env = { PATH: process.env.PATH, HOME: process.env.HOME, ...envFor(mock) };
    const rpc = spawnRpc(kind, env);
    if (withMock) {
      const init = await rpc.initialize();
      const listed = await rpc.request("tools/list");
      const names = (listed.result?.tools ?? []).map((t) => t.name);
      let log = [];
      let text;
      if (probe) {
        mock.setCase([{ method: "GET", path: "/api/v2/status", response: { ok: true } }]);
        const result = await rpc.request("tools/call", { name: "get_status", arguments: {} });
        text = result.result?.content?.[0]?.text;
        log = mock.take();
      }
      await rpc.close();
      outcome[kind] = {
        tools: names.length,
        init: { ...init.result, serverInfo: init.result.serverInfo.name },
        text,
        log,
        stderr: rpc.stderr,
        code: (await rpc.exit).code,
      };
    } else {
      outcome[kind] = { code: (await rpc.exit).code, stderr: rpc.stderr };
      rpc.proc.stdin.end();
    }
    await mock.close();
  }
  const ok = exact(outcome.node, outcome.rust);
  if (!ok) fail(`startup: ${label}`, firstDiff(outcome.node, outcome.rust));
  return { label, ok };
}

async function runStartupChecks() {
  const base = (mock, extra = {}) => ({ TDARR_URL: mock.origin, ...extra });
  const results = [];
  results.push(await runVariant("no URL (stderr + exit code)", () => ({}), { withMock: false }));
  results.push(
    await runVariant(
      "blank URL does not fall back to TDARR_SERVER",
      (m) => ({
        TDARR_URL: "  ",
        TDARR_SERVER: m.origin,
      }),
      { withMock: false },
    ),
  );
  results.push(
    await runVariant("TDARR_SERVER only", (m) => ({ TDARR_SERVER: m.origin, TDARR_API_KEY: "k" })),
  );
  results.push(
    await runVariant("URL without scheme", (m) => ({ TDARR_URL: m.origin.replace("http://", "") })),
  );
  results.push(
    await runVariant("URL with trailing slashes and upper-case scheme", (m) => ({
      TDARR_URL: `${m.origin.replace("http://", "HTTP://")}///`,
    })),
  );
  results.push(
    await runVariant("api key is trimmed", (m) => base(m, { TDARR_API_KEY: "  tapi_x  " })),
  );
  results.push(await runVariant("no api key omits the header", (m) => base(m)));
  results.push(
    await runVariant("blank api key omits the header", (m) => base(m, { TDARR_API_KEY: "   " })),
  );
  for (const value of [
    "",
    "false",
    "0",
    "no",
    "yes",
    "true",
    "TRUE",
    "True",
    "1",
    " true ",
    "2",
    "on",
  ])
    results.push(
      await runVariant(`TDARR_ALLOW_DESTRUCTIVE=${JSON.stringify(value)}`, (m) =>
        base(m, { TDARR_ALLOW_DESTRUCTIVE: value }),
      ),
    );
  return results;
}

function report({ rows, modeSummary, startup, startupChecks }) {
  const mark = (v) => (v === undefined ? "-" : v ? "ok" : "DIFF");
  const list = [...rows.values()].filter((r) => Object.values(r.modes).some((m) => m.listed));
  console.log("\ntools:");
  console.log(
    [
      pad("tool", 32),
      pad("modes", 10),
      pad("rust", 6),
      pad("schema", 7),
      pad("descr", 6),
      pad("annot", 6),
      pad("valid", 8),
      "calls",
    ].join(" "),
  );
  let matched = 0;
  for (const r of list) {
    const present = Object.entries(r.modes).filter(([, m]) => m.listed);
    const modes = present.map(([k]) => k).join(",");
    const all = r.modes.all ?? {};
    const calls = Object.entries(r.modes)
      .map(([k, m]) => (m.calls ? `${k}:${m.calls.ok}/${m.calls.total}` : `${k}:none`))
      .join(" ");
    const valid = Object.entries(r.modes)
      .filter(([, m]) => m.validation)
      .map(([k, m]) => `${k[0]}${m.validation}`)
      .join(" ");
    const good = present.every(([, m]) => m.rust && m.schema && m.description && m.annotations);
    if (good && present.length) matched++;
    console.log(
      [
        pad(r.name, 32),
        pad(modes, 10),
        pad(present.every(([, m]) => m.rust) ? "listed" : "MISSING", 6),
        pad(mark(all.schema), 7),
        pad(mark(all.description), 6),
        pad(mark(all.annotations), 6),
        pad(valid || "-", 8),
        calls,
      ].join(" "),
    );
  }

  console.log("\ntools/list per gating mode:");
  for (const m of modeSummary)
    console.log(
      `  ${pad(m.mode, 6)} original ${pad(m.node, 3)} rust ${pad(m.rust, 3)} identical ${m.identical}`,
    );

  console.log("\nstartup and configuration checks:");
  for (const s of startupChecks) console.log(`  ${mark(s.ok)} ${s.label}`);
  console.log(
    `  time to initialize response: node ${startup.node.toFixed(0)} ms, rust ${startup.rust.toFixed(0)} ms`,
  );
  console.log(
    "  note: tool field `execution` (emitted by the TS SDK) is not compared: rmcp has no such field",
  );

  console.log(
    `\nsummary: ${list.length} tools in original, ${matched} identical in every mode they are listed`,
  );

  if (known.length) {
    console.log(
      `\n${known.length} known difference(s), not counted in the columns above (malformed tools/call params, lone surrogates):`,
    );
    const kinds = new Map(known.map((k) => [k.detail.slice(0, 300), k.where]));
    for (const [detail, where] of [...kinds].slice(0, 6)) console.log(`  - ${where}: ${detail}`);
  }

  if (failures.length) {
    console.log(`\n${failures.length} difference(s):`);
    const limit = verbose ? failures.length : 40;
    for (const f of failures.slice(0, limit))
      console.log(`  - ${f.where}: ${verbose ? f.detail : String(f.detail).slice(0, 400)}`);
    if (failures.length > limit)
      console.log(`  ... ${failures.length - limit} more (use --verbose)`);
  } else console.log("\nno differences");

  process.exit(failures.length ? 1 : 0);
}

main().catch((e) => {
  console.error(e);
  process.exit(2);
});
