//! Checks that decoding accepts only messages that follow the contract.

use camlo_protocol::{
    Action, CodecError, CommandEnvelope, MAX_MESSAGE_BYTES, ModelMessage, ModelOutput, decode,
    encode,
};
use proptest::prelude::*;

const READ_FILE: &str = r#"{"protocol_version":1,"output":{"type":"action","action":{"type":"read_file","path":"src/main.rs","lines":{"start":1,"end":20}}}}"#;

fn decode_model(json: &str) -> Result<ModelMessage, CodecError> {
    decode(json.as_bytes())
}

/// Replaces part of a valid message, so each case has exactly one defect.
fn altered(from: &str, to: &str) -> String {
    assert_eq!(READ_FILE.matches(from).count(), 1, "{from}");
    READ_FILE.replace(from, to)
}

#[test]
fn accepts_a_valid_action() {
    let message = decode_model(READ_FILE).unwrap();
    let ModelOutput::Action {
        action: Action::ReadFile { path, lines },
    } = &message.output
    else {
        panic!("unexpected output: {message:?}");
    };
    assert_eq!(path.as_str(), "src/main.rs");
    assert_eq!((lines.start().get(), lines.end().get()), (1, 20));
    assert_eq!(encode(&message).unwrap(), READ_FILE.as_bytes());
}

#[test]
fn rejects_malformed_json() {
    let deep = "[".repeat(100_000);
    let nested = altered(r#""src/main.rs""#, &("[".repeat(200) + &"]".repeat(200)));
    let trailing = format!("{READ_FILE}{READ_FILE}");
    for json in ["", "{", "nul", &READ_FILE[1..], &deep, &nested, &trailing] {
        let result = decode_model(json);
        assert!(
            matches!(result, Err(CodecError::Malformed(_))),
            "{result:?}"
        );
    }
    let not_utf8 = decode::<ModelMessage>(b"\"\xff\"");
    assert!(matches!(not_utf8, Err(CodecError::Malformed(_))));
}

#[test]
fn reports_unsupported_versions_before_other_problems() {
    for json in [
        altered(r#""protocol_version":1"#, r#""protocol_version":0"#),
        altered(r#""protocol_version":1"#, r#""protocol_version":2"#),
        r#"{"protocol_version":2,"new_field":[]}"#.to_owned(),
    ] {
        let result = decode_model(&json);
        assert!(
            matches!(result, Err(CodecError::UnsupportedVersion(_))),
            "{json}: {result:?}"
        );
    }
}

#[test]
fn rejects_data_outside_the_contract() {
    let version = r#""protocol_version":1"#;
    let long_path = format!(r#""{}""#, "x".repeat(1_025));
    for json in [
        // Invalid or missing versions.
        altered(version, r#""protocol_version":"1""#),
        altered(version, r#""protocol_version":1.0"#),
        altered(version, r#""protocol_version":-1"#),
        altered(version, r#""protocol_version":null"#),
        altered(r#""protocol_version":1,"#, ""),
        // Unknown variants.
        altered(r#""read_file""#, r#""run_shell""#),
        altered(r#""type":"action""#, r#""type":"plan""#),
        // Unknown and missing fields, at every level.
        altered(version, r#""protocol_version":1,"extra":1"#),
        altered(r#""type":"action""#, r#""type":"action","extra":1"#),
        altered(r#""type":"read_file""#, r#""type":"read_file","extra":1"#),
        altered(r#""start":1"#, r#""start":1,"extra":1"#),
        altered(r#""path":"src/main.rs","#, ""),
        // Duplicate keys, at every level.
        altered(version, r#""protocol_version":1,"protocol_version":1"#),
        altered(r#""type":"action""#, r#""type":"action","type":"action""#),
        altered(
            r#""type":"read_file""#,
            r#""type":"read_file","type":"read_file""#,
        ),
        altered(r#""path""#, r#""path":"other.rs","path""#),
        altered(r#""start":1"#, r#""start":1,"start":1"#),
        // Wrong types and values out of bounds.
        altered(r#""src/main.rs""#, "7"),
        altered(r#""src/main.rs""#, r#""""#),
        altered(r#""src/main.rs""#, &long_path),
        altered(r#""start":1"#, r#""start":0"#),
        altered(r#""start":1"#, r#""start":21"#),
        altered(r#""end":20"#, r#""end":4294967296"#),
        "[]".to_owned(),
        r#"[1,{"type":"answer","text":"ok"}]"#.to_owned(),
        "null".to_owned(),
    ] {
        let result = decode_model(&json);
        assert!(
            matches!(result, Err(CodecError::Invalid(_))),
            "{json}: {result:?}"
        );
    }
}

#[test]
fn rejects_objects_written_as_arrays() {
    let result = decode_model(&altered(r#"{"start":1,"end":20}"#, "[1,20]"));
    assert!(
        matches!(result, Err(CodecError::UnexpectedStructure)),
        "{result:?}"
    );
}

#[test]
fn rejects_fields_in_variants_without_data() {
    let json = r#"{"protocol_version":1,"session_id":"s","task_id":"t","command":{"type":"cancel_task","extra":1}}"#;
    assert!(decode::<CommandEnvelope>(json.as_bytes()).is_err());
    assert!(decode::<CommandEnvelope>(json.replace(r#","extra":1"#, "").as_bytes()).is_ok());
}

#[test]
fn rejects_oversized_messages_before_parsing() {
    let padding = " ".repeat(MAX_MESSAGE_BYTES - READ_FILE.len());
    assert!(decode_model(&format!("{READ_FILE}{padding}")).is_ok());
    assert!(matches!(
        decode_model(&format!("{READ_FILE}{padding} ")),
        Err(CodecError::TooLarge { .. })
    ));
}

fn any_json() -> impl Strategy<Value = serde_json::Value> {
    let leaf = prop_oneof![
        Just(serde_json::Value::Null),
        any::<bool>().prop_map(Into::into),
        any::<i64>().prop_map(Into::into),
        any::<String>().prop_map(Into::into),
    ];
    let key = prop_oneof![
        Just("type".to_owned()),
        Just("action".to_owned()),
        Just("path".to_owned()),
        any::<String>(),
    ];
    leaf.prop_recursive(6, 64, 8, move |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..8).prop_map(Into::into),
            prop::collection::btree_map(key.clone(), inner, 0..8)
                .prop_map(|map| serde_json::Value::Object(map.into_iter().collect())),
        ]
    })
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..2_048)) {
        prop_assert!(decode::<ModelMessage>(&bytes).is_err());
    }

    #[test]
    fn arbitrary_output_never_panics(output in any_json()) {
        let json = serde_json::json!({ "protocol_version": 1, "output": output });
        let _ = decode_model(&json.to_string());
    }

    #[test]
    fn nesting_of_any_depth_is_rejected(depth in 1_usize..50_000, object in any::<bool>()) {
        let (open, close) = if object { (r#"{"a":"#, "}") } else { ("[", "]") };
        let value = format!("{}0{}", open.repeat(depth), close.repeat(depth));
        prop_assert!(decode_model(&altered(r#""src/main.rs""#, &value)).is_err());
    }

    #[test]
    fn unicode_text_survives_a_round_trip(text in any::<String>()) {
        let json = serde_json::json!({
            "protocol_version": 1,
            "output": { "type": "answer", "text": text },
        });
        let message = decode_model(&json.to_string()).unwrap();
        prop_assert_eq!(decode::<ModelMessage>(&encode(&message).unwrap()).unwrap(), message);
    }
}
