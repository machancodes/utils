use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedEnd,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedEnd => write!(formatter, "packet ended before the expected data"),
        }
    }
}

impl Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::ParseError;
    use std::error::Error;

    #[test]
    fn unexpected_end_has_readable_message() {
        assert_eq!(
            ParseError::UnexpectedEnd.to_string(),
            "packet ended before the expected data"
        );
    }

    #[test]
    fn can_be_used_as_a_boxed_standard_error() {
        let error: Box<dyn Error> = Box::new(ParseError::UnexpectedEnd);

        assert_eq!(error.to_string(), "packet ended before the expected data");
    }
}
