//! Strict, bounded JSON encoding and decoding of versioned messages.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::{CommandEnvelope, EventEnvelope, ModelMessage, ProtocolVersion, UnsupportedVersion};

/// The maximum size of an encoded message.
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;

/// A versioned message that can be encoded and decoded.
pub trait Message: Serialize + DeserializeOwned + JsonSchema + sealed::Sealed {}

impl Message for CommandEnvelope {}
impl Message for EventEnvelope {}
impl Message for ModelMessage {}

mod sealed {
    pub trait Sealed {}

    impl Sealed for crate::CommandEnvelope {}
    impl Sealed for crate::EventEnvelope {}
    impl Sealed for crate::ModelMessage {}
}

/// Why a message was rejected.
///
/// The JSON errors can quote parts of the message, so treat their text as
/// untrusted and possibly sensitive.
#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("message has {actual} bytes, more than the limit of {MAX_MESSAGE_BYTES}")]
    TooLarge { actual: usize },
    #[error(transparent)]
    UnsupportedVersion(#[from] UnsupportedVersion),
    /// The input is not valid JSON or is nested too deeply.
    #[error("malformed JSON")]
    Malformed(#[source] serde_json::Error),
    /// The input is valid JSON but breaks the message contract.
    #[error("message does not match the protocol")]
    Invalid(#[source] serde_json::Error),
    /// The input writes an object as an array, which Serde tolerates.
    #[error("message structure does not match the protocol")]
    UnexpectedStructure,
}

/// Encodes a message as compact JSON.
pub fn encode<M: Message>(message: &M) -> Result<Vec<u8>, CodecError> {
    let bytes = serde_json::to_vec(message).map_err(CodecError::Invalid)?;
    check_size(&bytes)?;
    Ok(bytes)
}

/// Decodes one JSON message and rejects anything outside the contract.
pub fn decode<M: Message>(bytes: &[u8]) -> Result<M, CodecError> {
    #[derive(Deserialize)]
    struct Header {
        protocol_version: u32,
    }

    check_size(bytes)?;
    let input: Value = serde_json::from_slice(bytes).map_err(CodecError::Malformed)?;
    // Read the version first: another version may have different fields, and
    // reporting those would hide the actual problem.
    let header: Header = serde_json::from_slice(bytes).map_err(CodecError::Invalid)?;
    ProtocolVersion::try_from(header.protocol_version)?;

    // Decode from the bytes because `Value` silently merges duplicate keys.
    let message: M = serde_json::from_slice(bytes).map_err(CodecError::Invalid)?;
    // Derived Serde implementations also read objects written as arrays. Every
    // protocol field is mandatory, so a valid input equals its re-encoding.
    if serde_json::to_value(&message).map_err(CodecError::Invalid)? != input {
        return Err(CodecError::UnexpectedStructure);
    }
    Ok(message)
}

fn check_size(bytes: &[u8]) -> Result<(), CodecError> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(CodecError::TooLarge {
            actual: bytes.len(),
        });
    }
    Ok(())
}
