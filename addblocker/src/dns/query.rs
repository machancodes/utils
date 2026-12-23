use crate::dns::error::ParseError;
use crate::dns::header::{DnsHeader, HEADER_LENGTH};
use crate::dns::question::DnsQuestion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsQuery {
    pub header: DnsHeader,
    pub question: DnsQuestion,
    pub question_end: usize,
}

impl DnsQuery {
    pub fn parse(bytes: &[u8]) -> Result<DnsQuery, ParseError> {
        let header = DnsHeader::parse(bytes)?;
        ensure_is_query_with_question(&header)?;
        let (question, question_end) = DnsQuestion::parse(bytes, HEADER_LENGTH)?;

        Ok(DnsQuery {
            header,
            question,
            question_end,
        })
    }
}

fn ensure_is_query_with_question(header: &DnsHeader) -> Result<(), ParseError> {
    if header.is_response() {
        return Err(ParseError::NotAQuery);
    }
    if header.question_count == 0 {
        return Err(ParseError::NoQuestion);
    }
    Ok(())
}
