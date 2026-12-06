use std::fmt;

use oxblade::error::{Error as BladeError, ErrorKind};

/// An invalid Basecoat component input or a failure reported by oxblade.
///
/// ```
/// use oxblade_basecoat::Error;
/// assert_eq!(Error::InvalidId.to_string(), "invalid component ID");
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// An incompatible registration option or invalid component prop.
    InvalidConfig(&'static str),
    /// An empty, oversized, or malformed component ID.
    InvalidId,
    /// An attribute name that cannot be emitted in HTML.
    InvalidAttributeName,
    /// An attribute forbidden in a data-driven map.
    DisallowedAttribute(String),
    /// An attribute value that is not scalar.
    InvalidAttributeValue,
    /// An empty or unsafe URL.
    UnsafeUrl,
    /// A render input exceeded a package limit.
    LimitExceeded(&'static str),
    /// An error from the template engine.
    Blade(BladeError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(message) | Self::LimitExceeded(message) => f.write_str(message),
            Self::InvalidId => f.write_str("invalid component ID"),
            Self::InvalidAttributeName => f.write_str("invalid HTML attribute name"),
            Self::DisallowedAttribute(name) => write!(f, "disallowed secondary attribute {name:?}"),
            Self::InvalidAttributeValue => f.write_str("expected a scalar HTML attribute value"),
            Self::UnsafeUrl => f.write_str("unsafe or empty URL"),
            Self::Blade(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Blade(error) => Some(error),
            _ => None,
        }
    }
}

impl From<BladeError> for Error {
    fn from(error: BladeError) -> Self {
        Self::Blade(error)
    }
}

impl From<Error> for BladeError {
    fn from(error: Error) -> Self {
        match error {
            Error::Blade(error) => error,
            Error::LimitExceeded(message) => limit_error(message),
            other => render_error(other),
        }
    }
}

pub(crate) fn render_error(message: impl fmt::Display) -> BladeError {
    BladeError::new(ErrorKind::Render, message.to_string(), None)
}

pub(crate) fn limit_error(message: impl fmt::Display) -> BladeError {
    BladeError::new(ErrorKind::Limit, message.to_string(), None)
}
