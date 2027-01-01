//! Versioned envelopes for commands, events and model output.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::{
    ActionId, ActionRequest, Content, ModelOutput, SessionId, TaskId, TaskOutcome, Text,
    ToolResult, ValidationReport,
};

/// The protocol version implemented by this crate.
///
/// A value of this type always denotes [`ProtocolVersion::NUMBER`], so a message
/// with another version cannot be represented.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct ProtocolVersion(());

impl ProtocolVersion {
    pub const NUMBER: u32 = 1;
}

/// A message uses a protocol version this crate does not implement.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "protocol version {0} is not supported, expected {number}",
    number = ProtocolVersion::NUMBER
)]
pub struct UnsupportedVersion(pub u32);

impl TryFrom<u32> for ProtocolVersion {
    type Error = UnsupportedVersion;

    fn try_from(number: u32) -> Result<Self, Self::Error> {
        if number == Self::NUMBER {
            Ok(Self(()))
        } else {
            Err(UnsupportedVersion(number))
        }
    }
}

impl From<ProtocolVersion> for u32 {
    fn from(_: ProtocolVersion) -> Self {
        ProtocolVersion::NUMBER
    }
}

impl JsonSchema for ProtocolVersion {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "ProtocolVersion".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "integer", "const": Self::NUMBER })
    }
}

/// A request from a frontend to the harness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommandEnvelope {
    pub protocol_version: ProtocolVersion,
    pub session_id: SessionId,
    pub task_id: TaskId,
    pub command: Command,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    StartTask {
        mode: TaskMode,
        request: Text<1, 65_536>,
    },
    /// Answer an [`Event::ApprovalRequested`].
    DecideApproval {
        action_id: ActionId,
        decision: ApprovalDecision,
    },
    CancelTask {},
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TaskMode {
    /// Answer questions.
    Chat,
    /// Work on the code of the workspace.
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approve,
    Reject,
}

/// A notification from the harness to frontends and the journal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventEnvelope {
    pub protocol_version: ProtocolVersion,
    pub session_id: SessionId,
    pub task_id: TaskId,
    /// Position of the event within its task.
    pub sequence: u64,
    pub event: Event,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    TaskStarted {},
    /// A fragment of model text, to display while it is generated.
    TextDelta {
        text: Content,
    },
    ApprovalRequested {
        request: ActionRequest,
    },
    ActionStarted {
        request: ActionRequest,
    },
    ActionFinished {
        result: ToolResult,
    },
    ValidationFinished {
        report: ValidationReport,
    },
    TaskFinished {
        outcome: TaskOutcome,
    },
}

/// The structured output of one model call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelMessage {
    pub protocol_version: ProtocolVersion,
    pub output: ModelOutput,
}
