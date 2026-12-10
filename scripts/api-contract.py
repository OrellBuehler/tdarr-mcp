#!/usr/bin/env python3
import argparse
import json
import os
import re
import sys
from urllib.parse import parse_qsl

METHODS = ("get", "post", "put", "patch", "delete")
GAPS = "spec gaps"
TYPES = {
    "string": lambda v: isinstance(v, str),
    "integer": lambda v: isinstance(v, int) and not isinstance(v, bool),
    "number": lambda v: isinstance(v, (int, float)) and not isinstance(v, bool),
    "boolean": lambda v: isinstance(v, bool),
    "array": lambda v: isinstance(v, list),
    "object": lambda v: isinstance(v, dict),
    "null": lambda v: v is None,
}


def operations(spec):
    out = {}
    for path, item in spec.get("paths", {}).items():
        for method in METHODS:
            if method in item:
                out[(method.upper(), path)] = item[method]
    return out


def match(ops, method, path):
    parts = path.split("/")
    best = None
    for m, template in ops:
        if m != method:
            continue
        tparts = template.split("/")
        if len(tparts) != len(parts):
            continue
        if all(t == p or (t.startswith("{") and p) for t, p in zip(tparts, parts)):
            literal = sum(t == p for t, p in zip(tparts, parts))
            if best is None or literal > best[0]:
                best = (literal, template)
    return best[1] if best else None


def query_params(op):
    return {p["name"] for p in op.get("parameters", []) if p.get("in") == "query"}


def body_schema(op):
    body = op.get("requestBody")
    if not body:
        return None, False
    schema = body.get("content", {}).get("application/json", {}).get("schema")
    return schema, bool(body.get("required"))


def check_value(schema, value, where, out):
    if not schema:
        return
    if "oneOf" in schema or "anyOf" in schema:
        options = schema.get("oneOf") or schema.get("anyOf")
        for option in options:
            attempt = []
            check_value(option, value, where, attempt)
            if not attempt:
                return
        out.append(f"{where}: matches none of the allowed shapes")
        return
    kind = schema.get("type")
    kinds = kind if isinstance(kind, list) else [kind] if kind else []
    if kinds and not any(TYPES[k](value) for k in kinds):
        out.append(f"{where}: expected {'/'.join(kinds)}, got {type(value).__name__}")
        return
    if "enum" in schema and value not in schema["enum"]:
        out.append(f"{where}: {value!r} is not one of {schema['enum']}")
    if "minimum" in schema and isinstance(value, (int, float)) and value < schema["minimum"]:
        out.append(f"{where}: {value} is below the minimum {schema['minimum']}")
    if "maximum" in schema and isinstance(value, (int, float)) and value > schema["maximum"]:
        out.append(f"{where}: {value} is above the maximum {schema['maximum']}")
    if isinstance(value, dict):
        props = schema.get("properties", {})
        for name in schema.get("required", []):
            if name not in value:
                out.append(f"{where}: missing required property {name}")
        extra = schema.get("additionalProperties")
        for name, item in value.items():
            if name in props:
                check_value(props[name], item, f"{where}.{name}", out)
            elif isinstance(extra, dict):
                check_value(extra, item, f"{where}.{name}", out)
            elif props and extra is not True:
                out.append(f"{where}: unknown property {name}")
    if isinstance(value, list) and isinstance(schema.get("items"), dict):
        for i, item in enumerate(value):
            check_value(schema["items"], item, f"{where}[{i}]", out)


def read_scope(path):
    rules = []
    section = None
    for line in open(path):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        if line.startswith("["):
            section = line.strip("[]")
            continue
        rules.append((section, line))
    return rules


def rule_matches(rule, key):
    method, _, pattern = rule.rpartition(" ")
    if method and method != key[0]:
        return False
    regex = "".join(".*" if c == "*" else re.escape(c) for c in pattern)
    return re.fullmatch(regex, key[1]) is not None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--spec", default="tdarr-openapi.json")
    parser.add_argument("--log", default="target/api/requests.log")
    parser.add_argument("--scope", default="api-scope.txt")
    parser.add_argument("--out", default="target/api/endpoints.json")
    parser.add_argument("--summary")
    args = parser.parse_args()

    spec = json.load(open(args.spec))
    ops = operations(spec)
    rules = read_scope(args.scope)
    problems = []
    tools = {}
    used = {}

    for line in open(args.log):
        tool, method, path, query, body = line.rstrip("\n").split("\t")
        tools.setdefault(tool, 0)
        if not method:
            continue
        tools[tool] += 1
        template = match(ops, method, path)
        if template is None:
            problems.append(f"{tool}: {method} {path} is not in the spec")
            continue
        key = (method, template)
        used.setdefault(key, set()).add(tool)
        op = ops[key]
        if op.get("deprecated"):
            problems.append(f"{tool}: {method} {template} is deprecated")
        allowed = query_params(op)
        for name, _ in parse_qsl(query, keep_blank_values=True):
            if name not in allowed:
                problems.append(f"{tool}: {method} {template} has no query parameter {name}")
        schema, required = body_schema(op)
        if body and schema is None:
            problems.append(f"{tool}: {method} {template} takes no request body")
        elif body:
            found = []
            check_value(schema, json.loads(body), "body", found)
            problems += [f"{tool}: {method} {template} {p}" for p in found]
        elif required:
            problems.append(f"{tool}: {method} {template} requires a request body")

    for tool, calls in tools.items():
        if calls == 0:
            problems.append(f"{tool}: no test calls it, so its endpoints are unknown")

    excluded = {}
    uncovered = []
    hits = {rule: 0 for rule in rules if rule[0] != GAPS}
    for key in ops:
        if key in used:
            continue
        rule = next((r for r in hits if rule_matches(r[1], key)), None)
        if rule:
            hits[rule] += 1
            excluded[key] = rule[0]
        else:
            uncovered.append(key)
    for rule, count in hits.items():
        if count == 0:
            problems.append(f"{args.scope}: {rule[1]} matches no operation without a tool")
    for method, path in sorted(uncovered, key=lambda k: (k[1], k[0])):
        problems.append(f"{method} {path} has no tool and is not listed in {args.scope}")

    known = {line for section, line in rules if section == GAPS}
    problems = sorted(set(problems))
    stale = known - set(problems)
    problems = [p for p in problems if p not in known] + [f"{args.scope}: known problem no longer occurs: {p}" for p in sorted(stale)]

    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    json.dump(
        [{"method": m, "path": p, "tools": sorted(t)} for (m, p), t in sorted(used.items(), key=lambda i: (i[0][1], i[0][0]))],
        open(args.out, "w"),
        indent=1,
    )

    counts = {}
    for section in excluded.values():
        counts[section] = counts.get(section, 0) + 1
    version = open(os.path.join(os.path.dirname(args.spec) or ".", "tdarr-openapi.version")).read().strip()
    lines = [
        f"## Tdarr API coverage (Tdarr {version})",
        "",
        ", ".join(
            [f"{len(ops)} operations: {len(used)} used by {len(tools)} tools"]
            + [f"{n} {s}" for s, n in sorted(counts.items())]
            + [f"{len(uncovered)} unaccounted for."]
        ),
        "",
    ]
    if problems:
        lines += [f"**{len(problems)} problems**", ""] + [f"- {p}" for p in problems] + [""]
    text = "\n".join(lines)
    print(text)
    if args.summary:
        open(args.summary, "a").write(text + "\n")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
