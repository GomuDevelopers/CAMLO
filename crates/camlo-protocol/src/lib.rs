//! Versioned messages and tool schemas shared by every CAMLO component.
//!
//! This crate is the base of the dependency graph: it depends on no other
//! workspace crate.

mod action;
mod envelope;
mod inference;
mod outcome;
mod text;

pub use action::{Action, ActionRequest, InvalidLineRange, LineRange, ModelOutput};
pub use envelope::{
    ApprovalDecision, Command, CommandEnvelope, Event, EventEnvelope, ModelMessage,
    ProtocolVersion, TaskMode, UnsupportedVersion,
};
pub use inference::{
    FinishReason, InferenceError, InferenceErrorCode, InferenceEvent, InferenceRequest,
    ProviderCapabilities, StructuredOutput, TokenUsage,
};
pub use outcome::{
    BudgetDimension, TaskOutcome, ToolErrorCode, ToolOutcome, ToolOutput, ToolResult,
    ValidationOutcome, ValidationReport,
};
pub use text::{
    ActionId, Content, FilePath, InvalidId, InvalidText, Name, Note, Prompt, SessionId, TaskId,
    Text,
};
