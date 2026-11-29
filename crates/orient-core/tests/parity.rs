use orient_core::{
    classic,
    extract::{self, Frame},
    Error,
};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::{Path, PathBuf},
};
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/parity/golden")
}
fn reference() -> Value {
    let mut buf = Vec::new();
    flate2::read::GzDecoder::new(File::open(root().join("outputs.json.gz")).unwrap())
        .read_to_end(&mut buf)
        .unwrap();
    serde_json::from_slice(&buf).unwrap()
}
fn expand(value: &Value, pool: &Value) -> Value {
    if let Some(i) = value.get("$ref") {
        return expand(&pool[i.as_u64().unwrap() as usize], pool);
    }
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), expand(v, pool)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(|v| expand(v, pool)).collect()),
        _ => value.clone(),
    }
}
fn resolve<'a>(mut value: &'a Value, pool: &'a Value) -> &'a Value {
    while let Some(i) = value.get("$ref") {
        value = &pool[i.as_u64().unwrap() as usize];
    }
    value
}
fn frames(case: &Value) -> Vec<Frame> {
    case["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| {
            let mut decoder = png::Decoder::new(BufReader::new(
                File::open(root().join(name.as_str().unwrap())).unwrap(),
            ));
            decoder.set_transformations(png::Transformations::EXPAND);
            let mut reader = decoder.read_info().unwrap();
            let mut data = vec![0; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut data).unwrap();
            assert_eq!(info.color_type, png::ColorType::Rgba);
            data.truncate(info.buffer_size());
            Frame {
                width: info.width as usize,
                height: info.height as usize,
                rgba: data,
            }
        })
        .collect()
}
fn outcome(result: orient_core::Result<Value>) -> Value {
    match result {
        Ok(v) => json!({"value":v}),
        Err(Error::Value(message)) => json!({"error":"ValueError","message":message}),
        Err(Error::Key(message)) => json!({"error":"KeyError","message":message}),
    }
}
fn difference(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            if x.len() != y.len() {
                return Some(format!("{path}: key counts {} != {}", x.len(), y.len()));
            }
            for (k, v) in x {
                if !y.contains_key(k) {
                    return Some(format!("{path}: missing {k}"));
                }
                if let Some(d) = difference(v, &y[k], &format!("{path}.{k}")) {
                    return Some(d);
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{path}: lengths {} != {}", x.len(), y.len()));
            }
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                if let Some(d) = difference(v, w, &format!("{path}[{i}]")) {
                    return Some(d);
                }
            }
            None
        }
        _ => {
            if a == b {
                None
            } else {
                Some(format!("{path}: {a} != {b}"))
            }
        }
    }
}
fn same(a: Value, b: &Value, label: &str) {
    if let Some(d) = difference(&a, b, label) {
        panic!("{d}")
    }
}
#[test]
fn normalized_pixel_parity() {
    let data = reference();
    let pool = &data["pool"];
    let cases = resolve(&resolve(&data["root"], pool)["images"], pool)
        .as_array()
        .unwrap();
    for item in cases {
        let case = expand(item, pool);
        let images = frames(&case);
        let label = case["name"].as_str().unwrap();
        same(
            outcome(extract::analyze(&images)),
            &case["analysis"],
            &format!("{label}.analysis"),
        );
        same(
            outcome(classic::analyze(&images)),
            &case["classic"],
            &format!("{label}.classic"),
        );
        for sample in case["samples"].as_array().unwrap() {
            same(
                outcome(
                    extract::sample_color(
                        &images[0],
                        sample["point"][0].as_f64().unwrap(),
                        sample["point"][1].as_f64().unwrap(),
                    )
                    .map(Value::String),
                ),
                &sample["expected"],
                &format!("{label}.sample"),
            );
        }
    }
}
#[test]
fn template_parity() {
    let data = reference();
    let pool = &data["pool"];
    let root = resolve(&data["root"], pool);
    for item in resolve(&root["expressions"], pool).as_array().unwrap() {
        let c = expand(item, pool);
        let args = c["args"].as_array().unwrap();
        let kwargs = &c["kwargs"];
        let get = |index: usize, name: &str| args.get(index).or_else(|| kwargs.get(name));
        let result = orient_core::template_engine::render_values(
            args[0].as_str().unwrap(),
            args[1].as_object().unwrap(),
            get(2, "schemes").and_then(Value::as_object),
            get(3, "image").and_then(Value::as_str),
            get(4, "custom").and_then(Value::as_object),
            get(5, "data").and_then(Value::as_object),
        );
        same(
            outcome(result.map(Value::String)),
            &c["expected"],
            &format!(
                "expression: {}",
                args[0]
                    .as_str()
                    .unwrap()
                    .chars()
                    .take(100)
                    .collect::<String>()
            ),
        );
    }
    for item in resolve(&root["templates"], pool).as_array().unwrap() {
        let c = expand(item, pool);
        // The frozen default palette the reference was rendered with; the engine's palettes are covered by tests/faithful.rs.
        let palette = resolve(&root["defaults"], pool)
            .as_array()
            .unwrap()
            .iter()
            .map(|d| expand(d, pool))
            .find(|d| {
                d["options"] == json!({"mode":c["mode"],"variant":"tonalspot","flavour":"default"})
            })
            .unwrap()["expected"]["value"]
            .clone();
        same(
            outcome(
                orient_core::template_engine::render(
                    c["text"].as_str().unwrap(),
                    &palette,
                    None,
                    None,
                )
                .map(Value::String),
            ),
            &c["expected"],
            c["name"].as_str().unwrap(),
        );
    }
}
#[test]
fn custom_scalar_parity() {
    let data: Value = serde_json::from_reader(
        File::open(root().parent().unwrap().join("golden-api.json")).unwrap(),
    )
    .unwrap();
    for case in data["templates"].as_array().unwrap() {
        same(
            outcome(
                orient_core::template_engine::render_values(
                    case["template"].as_str().unwrap(),
                    case["values"].as_object().unwrap(),
                    None,
                    None,
                    case["custom"].as_object(),
                    None,
                )
                .map(Value::String),
            ),
            &case["expected"],
            "custom scalar",
        );
    }
}
