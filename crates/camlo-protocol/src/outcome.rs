//! Results of tools, validation checks and tasks.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{ActionId, Content, FilePath, LineRange, Name, Note};

/// The result of one requested action.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolResult {
    pub action_id: ActionId,
    pub outcome: ToolOutcome,
}

/// How an action ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ToolOutcome {
    Succeeded {
        output: ToolOutput,
    },
    Failed {
        code: ToolErrorCode,
        message: Note,
    },
    /// The action was refused by policy or by the user and did not run.
    Denied {
        reason: Note,
    },
    /// The action was stopped before it ended.
    Cancelled {},
}

/// What a successful action returned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ToolOutput {
    FileRead {
        path: FilePath,
        /// Lines present in `content`, which may be fewer than requested.
        lines: LineRange,
        content: Content,
        /// Whether requested lines were left out because of a size limit.
        truncated: bool,
    },
    TextReplaced {
        path: FilePath,
    },
}

/// Why a tool failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolErrorCode {
    NotFound,
    NotText,
    LinesOutOfRange,
    TextNotFound,
    TextNotUnique,
    FileChanged,
    TimedOut,
    Io,
}

/// The result of one validation check, such as a build or a test suite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidationReport {
    pub check: Name,
    pub outcome: ValidationOutcome,
}

/// How a validation check ended. Only `Passed` is evidence of success.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ValidationOutcome {
    Passed {},
    /// The check ran to its end and reported a failure.
    Failed {
        exit_code: i32,
        diagnostics: Content,
    },
    /// The check was deliberately not run.
    Skipped {
        reason: Note,
    },
    /// The check could not start or did not run to its end.
    Incomplete {
        reason: Note,
    },
}

/// The final state of a task.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TaskOutcome {
    /// A question was answered without changing the workspace.
    Answered {
        text: Content,
    },
    /// The harness accepted the work, based on the listed validation reports.
    Completed {
        summary: Note,
        validations: Vec<ValidationReport>,
    },
    Failed {
        reason: Note,
    },
    Cancelled {},
    BudgetExhausted {
        dimension: BudgetDimension,
    },
}

/// The limit that stopped a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BudgetDimension {
    ContextTokens,
    OutputTokens,
    InferenceCalls,
    ToolCalls,
    Retries,
    WallTime,
    ToolOutput,
}
