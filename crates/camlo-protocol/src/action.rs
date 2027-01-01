//! What a model may ask for, and how the harness identifies it.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{ActionId, Content, FilePath, Note, Text};

/// An inclusive range of line numbers, starting at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "RawLineRange", deny_unknown_fields)]
#[schemars(!try_from)]
pub struct LineRange {
    start: NonZeroU32,
    /// Last line, included. It must not be lower than `start`.
    end: NonZeroU32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLineRange {
    start: NonZeroU32,
    end: NonZeroU32,
}

/// The end of a [`LineRange`] comes before its start.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("line range ends at {end}, before its start at {start}")]
pub struct InvalidLineRange {
    pub start: NonZeroU32,
    pub end: NonZeroU32,
}

impl LineRange {
    pub fn new(start: NonZeroU32, end: NonZeroU32) -> Result<Self, InvalidLineRange> {
        if start <= end {
            Ok(Self { start, end })
        } else {
            Err(InvalidLineRange { start, end })
        }
    }

    pub fn start(self) -> NonZeroU32 {
        self.start
    }

    pub fn end(self) -> NonZeroU32 {
        self.end
    }
}

impl TryFrom<RawLineRange> for LineRange {
    type Error = InvalidLineRange;

    fn try_from(raw: RawLineRange) -> Result<Self, Self::Error> {
        Self::new(raw.start, raw.end)
    }
}

/// An operation the model can request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Read a range of lines from a text file.
    ReadFile { path: FilePath, lines: LineRange },
    /// Replace the only occurrence of `old_text` in a file with `new_text`.
    ReplaceText {
        path: FilePath,
        old_text: Text<1, 16_384>,
        new_text: Text<0, 16_384>,
    },
}

/// The decision returned by the model for one inference call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ModelOutput {
    /// Request one action.
    Action { action: Action },
    /// Answer the user without changing anything.
    Answer { text: Content },
    /// Claim that the requested work is done. This is not evidence of success.
    Complete { summary: Note },
}

/// An action accepted by the harness and given an identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActionRequest {
    pub action_id: ActionId,
    pub action: Action,
}
