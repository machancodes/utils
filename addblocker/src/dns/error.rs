use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedEnd,
    NameTooLong,
    CompressedName,
    InvalidLabelLength,
    NonAsciiLabel,
    NotAQuery,
    NoQuestion,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedEnd => write!(formatter, "packet ended before the expected data"),
            ParseError::NameTooLong => write!(formatter, "domain name is longer than 255 bytes"),
            ParseError::CompressedName => {
                write!(formatter, "compressed domain names are not supported")
            }
            ParseError::InvalidLabelLength => write!(formatter, "label length byte is invalid"),
            ParseError::NonAsciiLabel => write!(formatter, "label contains non-ASCII bytes"),
            ParseError::NotAQuery => write!(formatter, "packet is a response, not a query"),
            ParseError::NoQuestion => write!(formatter, "query has no question"),
        }
    }
}

impl Error for ParseError {}
