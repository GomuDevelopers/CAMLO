//! Contracts between the harness and inference providers.
//!
//! These types are exchanged within the process and have no version envelope.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::{Content, Name, Note, Prompt};

/// What a provider can do with its current model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderCapabilities {
    pub provider: Name,
    pub model: Name,
    /// Tokens available for the prompt and the output together.
    pub context_tokens: NonZeroU32,
    pub max_output_tokens: NonZeroU32,
    pub streaming: bool,
    /// Supported ways to constrain the output. Empty when there are none.
    pub structured_output: Vec<StructuredOutput>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructuredOutput {
    JsonSchema,
    Gbnf,
}

/// A bounded generation request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InferenceRequest {
    pub prompt: Prompt,
    pub max_output_tokens: NonZeroU32,
}

/// One item of a generation stream. `Finished` and `Failed` end the stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum InferenceEvent {
    Delta {
        text: Content,
    },
    Finished {
        reason: FinishReason,
        usage: TokenUsage,
    },
    Failed {
        error: InferenceError,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// The model ended its output.
    Stop,
    /// The output reached its token limit and may be incomplete.
    Length,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InferenceError {
    pub code: InferenceErrorCode,
    pub message: Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceErrorCode {
    Unavailable,
    ContextExceeded,
    TimedOut,
    Disconnected,
    InvalidResponse,
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;

    fn assert_round_trip<T>(value: T, expected: serde_json::Value)
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        assert_eq!(serde_json::to_value(&value).unwrap(), expected);
        assert_eq!(serde_json::from_value::<T>(expected).unwrap(), value);
    }

    #[test]
    fn requests_and_capabilities_round_trip() {
        let tokens = |count| NonZeroU32::new(count).unwrap();
        assert_round_trip(
            InferenceRequest {
                prompt: Prompt::new("Explique ce code").unwrap(),
                max_output_tokens: tokens(256),
            },
            json!({ "prompt": "Explique ce code", "max_output_tokens": 256 }),
        );
        assert_round_trip(
            ProviderCapabilities {
                provider: Name::new("fake").unwrap(),
                model: Name::new("scripted").unwrap(),
                context_tokens: tokens(4096),
                max_output_tokens: tokens(1024),
                streaming: true,
                structured_output: vec![StructuredOutput::JsonSchema, StructuredOutput::Gbnf],
            },
            json!({
                "provider": "fake",
                "model": "scripted",
                "context_tokens": 4096,
                "max_output_tokens": 1024,
                "streaming": true,
                "structured_output": ["json_schema", "gbnf"]
            }),
        );
    }

    #[test]
    fn stream_events_round_trip() {
        assert_round_trip(
            InferenceEvent::Delta {
                text: Content::new("é").unwrap(),
            },
            json!({ "type": "delta", "text": "é" }),
        );
        assert_round_trip(
            InferenceEvent::Finished {
                reason: FinishReason::Length,
                usage: TokenUsage {
                    prompt_tokens: 10,
                    output_tokens: 5,
                },
            },
            json!({
                "type": "finished",
                "reason": "length",
                "usage": { "prompt_tokens": 10, "output_tokens": 5 }
            }),
        );
        assert_round_trip(
            InferenceEvent::Failed {
                error: InferenceError {
                    code: InferenceErrorCode::Disconnected,
                    message: Note::new("connection closed").unwrap(),
                },
            },
            json!({
                "type": "failed",
                "error": { "code": "disconnected", "message": "connection closed" }
            }),
        );
    }
}
