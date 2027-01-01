//! Keeps the published schemas and examples in step with the Rust types.

use std::{collections::BTreeSet, fs, path::PathBuf};

use camlo_protocol::{CommandEnvelope, EventEnvelope, Message, ModelMessage, decode, encode};
use serde_json::Value;

/// Set this variable to rewrite the schemas instead of checking them.
const UPDATE_VARIABLE: &str = "CAMLO_UPDATE_SCHEMAS";

fn path(directory: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(directory)
        .join(format!("{name}.json"))
}

fn read(path: PathBuf) -> Value {
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Collects every `type` tag, which is a constant in schemas.
fn collect_tags(value: &Value, tags: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            let tag = map.get("type");
            if let Some(tag) = tag.and_then(|tag| tag.get("const").or(Some(tag))) {
                tags.extend(tag.as_str().map(str::to_owned));
            }
            map.values().for_each(|value| collect_tags(value, tags));
        }
        Value::Array(values) => values.iter().for_each(|value| collect_tags(value, tags)),
        _ => {}
    }
}

fn check<M: Message>(name: &str) {
    let schema = schemars::schema_for!(M).to_value();
    let schema_path = path("schemas", name);
    if std::env::var_os(UPDATE_VARIABLE).is_some() {
        let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        fs::write(&schema_path, text).unwrap();
    }
    assert!(
        read(schema_path) == schema,
        "the {name} schema is outdated; run the tests with {UPDATE_VARIABLE}=1 and review the change"
    );

    let examples = read(path("examples", name));
    for example in examples.as_array().expect("examples should be an array") {
        let message: M = decode(example.to_string().as_bytes())
            .unwrap_or_else(|error| panic!("{example}: {error:?}"));
        let encoded: Value = serde_json::from_slice(&encode(&message).unwrap()).unwrap();
        assert_eq!(&encoded, example);
    }

    let (mut expected, mut covered) = (BTreeSet::new(), BTreeSet::new());
    collect_tags(&schema, &mut expected);
    collect_tags(&examples, &mut covered);
    // JSON Schema also uses `type` for its own type names.
    for name in ["array", "boolean", "integer", "object", "string"] {
        expected.remove(name);
    }
    assert!(!expected.is_empty());
    let missing: Vec<_> = expected.difference(&covered).collect();
    assert!(missing.is_empty(), "no {name} example for {missing:?}");
}

#[test]
fn commands_match_the_published_contract() {
    check::<CommandEnvelope>("command");
}

#[test]
fn events_match_the_published_contract() {
    check::<EventEnvelope>("event");
}

#[test]
fn model_messages_match_the_published_contract() {
    check::<ModelMessage>("model-message");
}
