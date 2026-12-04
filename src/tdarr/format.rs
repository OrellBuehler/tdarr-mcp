use crate::error::{Error, Result};
use crate::schema::normalize;
use serde_json::{Map, Value};

pub fn stringify(data: &Value) -> String {
    match data {
        Value::String(s) => s.clone(),
        other => json_text(other),
    }
}

pub fn json_text(value: &Value) -> String {
    let mut out = String::new();
    write_json(&normalize(value), &mut out);
    out
}

fn write_json(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&js_number(n)),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                write_json(v, out);
            }
            out.push('}');
        }
    }
}

const MAX_SAFE: u64 = 9_007_199_254_740_991;

fn js_number(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        if i.unsigned_abs() <= MAX_SAFE {
            return i.to_string();
        }
    } else if let Some(u) = n.as_u64() {
        if u <= MAX_SAFE {
            return u.to_string();
        }
    }
    js_f64(n.as_f64().unwrap_or(0.0))
}

fn js_f64(f: f64) -> String {
    if f == 0.0 || !f.is_finite() {
        return if f.is_finite() {
            "0".into()
        } else {
            "null".into()
        };
    }
    let sci = format!("{:e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        if k == 1 {
            format!("{digits}e{sign}{}", e.abs())
        } else {
            format!("{}.{}e{sign}{}", &digits[..1], &digits[1..], e.abs())
        }
    };
    if f < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

pub fn encode_uri_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

pub fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

pub fn non_null<'a>(v: Option<&'a Value>) -> Option<&'a Value> {
    v.filter(|v| !v.is_null())
}

pub fn object_of(fields: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = Map::new();
    for (k, v) in fields {
        if let Some(v) = v {
            m.insert(k.to_string(), v);
        }
    }
    Value::Object(m)
}

fn read_null(v: &Value, key: &str) -> Result<()> {
    if v.is_null() {
        return Err(Error::named(
            "TypeError",
            format!("Cannot read properties of null (reading '{key}')"),
        ));
    }
    Ok(())
}

fn copy(f: &Value, key: &str) -> Option<Value> {
    prop(f, key).cloned()
}

pub fn summarize_file(f: &Value) -> Result<Value> {
    read_null(f, "_id")?;
    Ok(object_of(vec![
        (
            "_id",
            non_null(prop(f, "_id"))
                .or_else(|| prop(f, "file"))
                .cloned(),
        ),
        ("file", copy(f, "file")),
        ("library", copy(f, "DB")),
        ("container", copy(f, "container")),
        ("sizeMB", copy(f, "file_size")),
        ("durationSec", copy(f, "duration")),
        ("bitRate", copy(f, "bit_rate")),
        ("video", copy(f, "video_codec_name")),
        ("resolution", copy(f, "video_resolution")),
        ("audio", copy(f, "audio_codec_name")),
        ("transcodeStatus", copy(f, "TranscodeDecisionMaker")),
        ("healthStatus", copy(f, "HealthCheck")),
        ("lastTranscodeDate", copy(f, "lastTranscodeDate")),
        ("lastHealthCheckDate", copy(f, "lastHealthCheckDate")),
        ("holdUntil", copy(f, "holdUntil")),
        ("bumped", prop(f, "bumped").filter(|v| truthy(v)).cloned()),
    ]))
}

pub fn summarize_library(l: &Value) -> Result<Value> {
    read_null(l, "_id")?;
    Ok(object_of(vec![
        ("_id", copy(l, "_id")),
        ("name", copy(l, "name")),
        ("folder", copy(l, "folder")),
        ("priority", copy(l, "priority")),
        (
            "type",
            non_null(prop(l, "pluginStackType"))
                .or_else(|| prop(l, "type"))
                .cloned(),
        ),
        ("flowId", copy(l, "flowId")),
        (
            "pluginCount",
            prop(l, "pluginIDs")
                .and_then(Value::as_array)
                .map(|a| Value::from(a.len())),
        ),
        ("processLibrary", copy(l, "processLibrary")),
        ("scanOnStart", copy(l, "scanOnStart")),
        ("folderWatching", copy(l, "folderWatching")),
        ("cache", copy(l, "cache")),
        ("output", copy(l, "output")),
    ]))
}

pub fn summarize_flow(f: &Value) -> Result<Value> {
    read_null(f, "_id")?;
    Ok(object_of(vec![
        ("_id", copy(f, "_id")),
        ("name", copy(f, "name")),
        ("description", copy(f, "description")),
        (
            "nodeCount",
            prop(f, "flowPlugins")
                .and_then(Value::as_array)
                .map(|a| Value::from(a.len())),
        ),
        (
            "edgeCount",
            prop(f, "flowEdges")
                .and_then(Value::as_array)
                .map(|a| Value::from(a.len())),
        ),
    ]))
}

fn own_key_count(v: &Value) -> usize {
    match v {
        Value::Object(m) => m.len(),
        Value::Array(a) => a.len(),
        Value::String(s) => s.encode_utf16().count(),
        _ => 0,
    }
}

pub fn summarize_node(n: &Value) -> Result<Value> {
    read_null(n, "workers")?;
    let running = non_null(prop(n, "workers")).map_or(0, own_key_count);
    Ok(object_of(vec![
        ("_id", copy(n, "_id")),
        ("nodeName", copy(n, "nodeName")),
        ("nodePaused", copy(n, "nodePaused")),
        ("nodeVersion", copy(n, "nodeVersion")),
        ("remoteAddress", copy(n, "remoteAddress")),
        ("priority", copy(n, "priority")),
        ("workerLimits", copy(n, "workerLimits")),
        ("runningWorkers", Some(Value::from(running))),
        ("resStats", copy(n, "resStats")),
    ]))
}

pub fn summarize_nodes(data: &Value, detailed: bool) -> Result<Value> {
    if detailed {
        return Ok(data.clone());
    }
    let mut out = Map::new();
    match data {
        Value::Object(m) => {
            for (id, node) in m {
                out.insert(id.clone(), summarize_node(node)?);
            }
        }
        Value::Array(a) => {
            for (i, node) in a.iter().enumerate() {
                out.insert(i.to_string(), summarize_node(node)?);
            }
        }
        _ => return Ok(data.clone()),
    }
    Ok(normalize(&Value::Object(out)))
}

pub fn summarize_list(
    data: &Value,
    f: fn(&Value) -> Result<Value>,
    detailed: bool,
) -> Result<Value> {
    if detailed {
        return Ok(data.clone());
    }
    match data {
        Value::Array(items) => Ok(Value::Array(
            items.iter().map(f).collect::<Result<Vec<_>>>()?,
        )),
        Value::Object(m) => match m.get("array") {
            Some(Value::Array(items)) => {
                let mut out = m.clone();
                out.insert(
                    "array".into(),
                    Value::Array(items.iter().map(f).collect::<Result<Vec<_>>>()?),
                );
                Ok(Value::Object(out))
            }
            _ => Ok(data.clone()),
        },
        _ => Ok(data.clone()),
    }
}

pub fn tail(text: &str, lines: Option<i64>) -> String {
    let n = lines.unwrap_or(100);
    if n <= 0 {
        return text.to_string();
    }
    let parts: Vec<&str> = text.split('\n').collect();
    let start = parts.len().saturating_sub(n as usize);
    parts[start..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ok_passes_strings_through_unquoted_and_stringifies_objects() {
        assert_eq!(stringify(&json!("plain")), "plain");
        assert_eq!(stringify(&json!({"a": 1})), r#"{"a":1}"#);
        assert_eq!(stringify(&json!({"a": 1.0})), r#"{"a":1}"#);
    }

    #[test]
    fn numbers_print_like_javascript() {
        let parsed: Value = serde_json::from_str(
            "[1.0,1e3,-0,0.1,1e-7,123456789012,100000000000000000000,1e21,12345678901234567890,1.5e300,-1.5e-3,0.000001,123456789.123,9007199254740993]",
        )
        .unwrap();
        assert_eq!(
            json_text(&parsed),
            "[1,1000,0,0.1,1e-7,123456789012,100000000000000000000,1e+21,12345678901234567000,1.5e+300,-0.0015,0.000001,123456789.123,9007199254740992]"
        );
    }

    #[test]
    fn errors_render_like_string_of_an_error() {
        assert_eq!(Error::new("boom").to_string(), "Error: boom");
        assert_eq!(Error::text("boom").to_string(), "boom");
        assert_eq!(
            Error::named("TypeError", "fetch failed").to_string(),
            "TypeError: fetch failed"
        );
    }

    #[test]
    fn object_of_drops_absent_fields_but_keeps_null_and_false() {
        let v = object_of(vec![
            ("a", Some(json!(1))),
            ("b", None),
            ("c", Some(Value::Null)),
            ("d", Some(json!(false))),
        ]);
        assert_eq!(v, json!({"a": 1, "c": null, "d": false}));
    }

    #[test]
    fn summarize_file_keeps_the_useful_fields_and_drops_ffprobe_noise() {
        let out = summarize_file(&json!({
            "_id": "/media/a.mkv",
            "file": "/media/a.mkv",
            "DB": "lib1",
            "container": "mkv",
            "file_size": 4096,
            "video_codec_name": "h264",
            "TranscodeDecisionMaker": "Queued",
            "HealthCheck": "Success",
            "ffProbeData": {"streams": []}
        }))
        .unwrap();
        assert_eq!(
            out,
            json!({
                "_id": "/media/a.mkv",
                "file": "/media/a.mkv",
                "library": "lib1",
                "container": "mkv",
                "sizeMB": 4096,
                "video": "h264",
                "transcodeStatus": "Queued",
                "healthStatus": "Success"
            })
        );
    }

    #[test]
    fn summarize_file_falls_back_to_the_file_path_when_id_is_absent() {
        let out = summarize_file(&json!({"file": "/media/b.mkv"})).unwrap();
        assert_eq!(out["_id"], "/media/b.mkv");
    }

    #[test]
    fn summarize_file_only_keeps_bumped_when_truthy() {
        assert_eq!(
            summarize_file(&json!({"bumped": true})).unwrap(),
            json!({"bumped": true})
        );
        assert_eq!(
            summarize_file(&json!({"bumped": false})).unwrap(),
            json!({})
        );
    }

    #[test]
    fn summarize_library_counts_the_plugin_stack_and_prefers_plugin_stack_type() {
        let out = summarize_library(&json!({
            "_id": "lib1",
            "name": "Movies",
            "folder": "/media/movies",
            "pluginStackType": "flow",
            "type": "classic",
            "pluginIDs": [{"id": "a"}, {"id": "b"}]
        }))
        .unwrap();
        assert_eq!(
            out,
            json!({
                "_id": "lib1",
                "name": "Movies",
                "folder": "/media/movies",
                "type": "flow",
                "pluginCount": 2
            })
        );
    }

    #[test]
    fn summarize_node_reports_the_running_worker_count() {
        let out = summarize_node(&json!({
            "_id": "node1",
            "nodeName": "basement",
            "nodePaused": false,
            "workers": {"w1": {}, "w2": {}},
            "workerLimits": {"transcodecpu": 2}
        }))
        .unwrap();
        assert_eq!(
            out,
            json!({
                "_id": "node1",
                "nodeName": "basement",
                "nodePaused": false,
                "workerLimits": {"transcodecpu": 2},
                "runningWorkers": 2
            })
        );
    }

    #[test]
    fn summarize_nodes_maps_over_the_node_id_keys_and_honours_detailed() {
        let nodes =
            json!({"node1": {"_id": "node1", "nodeName": "a", "workers": {}, "extra": "keep"}});
        assert_eq!(
            summarize_nodes(&nodes, false).unwrap(),
            json!({"node1": {"_id": "node1", "nodeName": "a", "runningWorkers": 0}})
        );
        assert_eq!(summarize_nodes(&nodes, true).unwrap(), nodes);
    }

    #[test]
    fn summarize_list_maps_arrays_and_returns_raw_data_when_detailed() {
        let files = json!([{"_id": "/a.mkv", "ffProbeData": {}}]);
        assert_eq!(
            summarize_list(&files, summarize_file, false).unwrap(),
            json!([{"_id": "/a.mkv"}])
        );
        assert_eq!(summarize_list(&files, summarize_file, true).unwrap(), files);
    }

    #[test]
    fn summarize_list_maps_the_array_field_of_a_page_and_leaves_other_payloads_alone() {
        let page = json!({"total": 1, "array": [{"_id": "/a.mkv", "junk": 1}]});
        assert_eq!(
            summarize_list(&page, summarize_file, false).unwrap(),
            json!({"total": 1, "array": [{"_id": "/a.mkv"}]})
        );
        let other = json!({"message": "none"});
        assert_eq!(
            summarize_list(&other, summarize_file, false).unwrap(),
            other
        );
    }

    #[test]
    fn summarizing_a_null_item_fails_like_a_property_read_on_null() {
        let e = summarize_list(&json!([null]), summarize_file, false).unwrap_err();
        assert_eq!(
            e.to_string(),
            "TypeError: Cannot read properties of null (reading '_id')"
        );
    }

    #[test]
    fn tail_returns_the_last_n_lines_or_everything_for_0() {
        let log = "a\nb\nc\nd";
        assert_eq!(tail(log, Some(2)), "c\nd");
        assert_eq!(tail(log, Some(0)), log);
        assert_eq!(tail(log, None), log);
    }

    #[test]
    fn encodes_like_encode_uri_component() {
        assert_eq!(encode_uri_component("a b/c:d"), "a%20b%2Fc%3Ad");
        assert_eq!(encode_uri_component("it's(ok)*~!"), "it's(ok)*~!");
    }
}
