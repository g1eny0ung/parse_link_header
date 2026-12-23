use std::fmt;

/// A `Result` alias where the `Err` case is [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// An error encountered when parsing or serializing an HTTP `Link` header.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Error(pub(crate) ErrorKind);

impl Error {
    /// Returns the kind of error that occurred.
    pub fn kind(&self) -> ErrorKind {
        self.0
    }
}

/// Enum to indicate the type of error encountered.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// Failure to parse link value into URI
    InvalidURI,

    /// Malformed parameters
    MalformedParam,

    /// Missing `rel` parameter when required
    MissingRel,

    /// Invalid RFC 8187 extended parameter value
    InvalidExtValue,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ErrorKind::InvalidURI => write!(f, "unable to parse URI component"),
            ErrorKind::MalformedParam => write!(f, "malformed parameter list"),
            ErrorKind::MissingRel => write!(f, "missing 'rel' parameter"),
            ErrorKind::InvalidExtValue => write!(f, "invalid RFC 8187 extended parameter value"),
        }
    }
}

impl std::error::Error for Error {}
