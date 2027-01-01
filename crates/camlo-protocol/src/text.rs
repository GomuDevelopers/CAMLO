//! Bounded strings and identifiers.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

/// A string holding between `MIN` and `MAX` Unicode scalar values.
///
/// Characters are counted rather than bytes to match `minLength` and
/// `maxLength` in JSON Schema.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Text<const MIN: usize, const MAX: usize>(String);

/// A short name, such as a check, provider or model name.
pub type Name = Text<1, 128>;
/// A short explanation, such as an error message or a refusal reason.
pub type Note = Text<1, 4_096>;
/// A file path as written by its sender. It is not resolved or authorized.
pub type FilePath = Text<1, 1_024>;
/// Text entered by the user, written by the model or read from a file.
pub type Content = Text<0, 65_536>;
/// A complete prompt sent to an inference provider.
pub type Prompt = Text<1, 262_144>;

/// The length of a [`Text`] is out of bounds.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("text has {actual} characters, expected {min} to {max}")]
pub struct InvalidText {
    pub actual: usize,
    pub min: usize,
    pub max: usize,
}

impl<const MIN: usize, const MAX: usize> Text<MIN, MAX> {
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidText> {
        let value = value.into();
        let actual = value.chars().count();
        if (MIN..=MAX).contains(&actual) {
            Ok(Self(value))
        } else {
            Err(InvalidText {
                actual,
                min: MIN,
                max: MAX,
            })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<const MIN: usize, const MAX: usize> TryFrom<String> for Text<MIN, MAX> {
    type Error = InvalidText;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl<const MIN: usize, const MAX: usize> From<Text<MIN, MAX>> for String {
    fn from(text: Text<MIN, MAX>) -> Self {
        text.0
    }
}

impl<const MIN: usize, const MAX: usize> JsonSchema for Text<MIN, MAX> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("Text_{MIN}_{MAX}").into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "minLength": MIN, "maxLength": MAX })
    }
}

const MAX_ID_LENGTH: usize = 64;

/// An identifier is empty, too long or contains a forbidden character.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("identifiers must have 1 to 64 ASCII letters, digits, hyphens or underscores")]
pub struct InvalidId;

macro_rules! identifier {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, InvalidId> {
                let value = value.into();
                let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"-_".contains(&byte);
                if (1..=MAX_ID_LENGTH).contains(&value.len()) && value.bytes().all(allowed) {
                    Ok(Self(value))
                } else {
                    Err(InvalidId)
                }
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = InvalidId;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }

        impl From<$name> for String {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl JsonSchema for $name {
            fn inline_schema() -> bool {
                true
            }

            fn schema_name() -> Cow<'static, str> {
                stringify!($name).into()
            }

            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                json_schema!({ "type": "string", "pattern": "^[A-Za-z0-9_-]{1,64}$" })
            }
        }
    };
}

identifier!(
    /// Identifies a session, which groups related tasks.
    SessionId
);
identifier!(
    /// Identifies a task within a session.
    TaskId
);
identifier!(
    /// Identifies one requested action. The harness assigns it, never the model.
    ActionId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_limits_count_characters() {
        assert!(Text::<1, 3>::new("").is_err());
        assert!(Text::<1, 3>::new("été").is_ok());
        assert_eq!(
            Text::<1, 3>::new("étés"),
            Err(InvalidText {
                actual: 4,
                min: 1,
                max: 3
            })
        );
    }

    #[test]
    fn identifiers_accept_only_the_documented_format() {
        for valid in ["a", "task-1", "A_b-9", &"x".repeat(64)] {
            assert!(TaskId::new(valid).is_ok(), "{valid}");
        }
        for invalid in ["", "a b", "../x", "tâche", "a\n", &"x".repeat(65)] {
            assert!(TaskId::new(invalid).is_err(), "{invalid:?}");
        }
    }
}
