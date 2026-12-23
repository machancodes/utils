use crate::dns::bytes::read_u16;
use crate::dns::error::ParseError;

pub const HEADER_LENGTH: usize = 12;

const ID_OFFSET: usize = 0;
const FLAGS_OFFSET: usize = 2;
const QUESTION_COUNT_OFFSET: usize = 4;
const ANSWER_COUNT_OFFSET: usize = 6;
const AUTHORITY_COUNT_OFFSET: usize = 8;
const ADDITIONAL_COUNT_OFFSET: usize = 10;

const RESPONSE_BIT: u16 = 0x8000;
const OPCODE_SHIFT: u16 = 11;
const OPCODE_MASK: u16 = 0x000F;
const RECURSION_DESIRED_BIT: u16 = 0x0100;
const RESPONSE_CODE_MASK: u16 = 0x000F;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsHeader {
    pub id: u16,
    pub flags: u16,
    pub question_count: u16,
    pub answer_count: u16,
    pub authority_count: u16,
    pub additional_count: u16,
}

impl DnsHeader {
    pub fn parse(bytes: &[u8]) -> Result<DnsHeader, ParseError> {
        Ok(DnsHeader {
            id: read_u16(bytes, ID_OFFSET)?,
            flags: read_u16(bytes, FLAGS_OFFSET)?,
            question_count: read_u16(bytes, QUESTION_COUNT_OFFSET)?,
            answer_count: read_u16(bytes, ANSWER_COUNT_OFFSET)?,
            authority_count: read_u16(bytes, AUTHORITY_COUNT_OFFSET)?,
            additional_count: read_u16(bytes, ADDITIONAL_COUNT_OFFSET)?,
        })
    }

    pub fn is_response(&self) -> bool {
        self.flags & RESPONSE_BIT != 0
    }

    pub fn opcode(&self) -> u8 {
        ((self.flags >> OPCODE_SHIFT) & OPCODE_MASK) as u8
    }

    pub fn recursion_desired(&self) -> bool {
        self.flags & RECURSION_DESIRED_BIT != 0
    }

    pub fn response_code(&self) -> u8 {
        (self.flags & RESPONSE_CODE_MASK) as u8
    }
}
