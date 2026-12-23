use std::fmt;

use crate::dns::bytes::{U16_LENGTH, read_u16};
use crate::dns::error::ParseError;
use crate::dns::name::read_name;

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

impl fmt::Display for QueryType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryType::A => write!(formatter, "A"),
            QueryType::Aaaa => write!(formatter, "AAAA"),
            QueryType::Other(value) => write!(formatter, "TYPE{value}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsQuestion {
    pub name: String,
    pub query_type: QueryType,
    pub query_class: u16,
}

impl DnsQuestion {
    pub fn parse(bytes: &[u8], offset: usize) -> Result<(DnsQuestion, usize), ParseError> {
        let (name, type_offset) = read_name(bytes, offset)?;
        let class_offset = type_offset + U16_LENGTH;
        let question_end = class_offset + U16_LENGTH;

        let question = DnsQuestion {
            name,
            query_type: QueryType::from(read_u16(bytes, type_offset)?),
            query_class: read_u16(bytes, class_offset)?,
        };
        Ok((question, question_end))
    }
}
