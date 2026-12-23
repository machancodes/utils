const A_RECORD_TYPE: u16 = 1;
const AAAA_RECORD_TYPE: u16 = 28;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    A,
    Aaaa,
    Other(u16),
}

impl From<u16> for QueryType {
    fn from(value: u16) -> Self {
        match value {
            A_RECORD_TYPE => QueryType::A,
            AAAA_RECORD_TYPE => QueryType::Aaaa,
            other => QueryType::Other(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::QueryType;

    #[test]
    fn one_is_an_a_record_query() {
        assert_eq!(QueryType::from(1), QueryType::A);
    }

    #[test]
    fn twenty_eight_is_an_aaaa_record_query() {
        assert_eq!(QueryType::from(28), QueryType::Aaaa);
    }

    #[test]
    fn unknown_value_is_kept_as_other() {
        assert_eq!(QueryType::from(15), QueryType::Other(15));
    }
}
