use crate::dns::bytes::read_u16;
use crate::dns::error::ParseError;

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

#[cfg(test)]
mod tests {
    use super::DnsHeader;
    use crate::dns::error::ParseError;

    const EXAMPLE_COM_QUERY: [u8; 40] = [
        0x1a, 0x2b, 0x01, 0x20, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x07, b'e', b'x',
        b'a', b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 0x00, 0x00, 0x01, 0x00, 0x01, 0x00,
        0x00, 0x29, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn parses_every_field_of_a_captured_query() {
        let header = DnsHeader::parse(&EXAMPLE_COM_QUERY).expect("captured query should parse");

        assert_eq!(
            header,
            DnsHeader {
                id: 0x1a2b,
                flags: 0x0120,
                question_count: 1,
                answer_count: 0,
                authority_count: 0,
                additional_count: 1,
            }
        );
    }

    #[test]
    fn parses_header_of_exactly_twelve_bytes() {
        let header = DnsHeader::parse(&EXAMPLE_COM_QUERY[..12]).expect("twelve bytes should parse");

        assert_eq!(header.id, 0x1a2b);
        assert_eq!(header.question_count, 1);
    }

    #[test]
    fn rejects_input_shorter_than_twelve_bytes() {
        assert_eq!(
            DnsHeader::parse(&EXAMPLE_COM_QUERY[..11]),
            Err(ParseError::UnexpectedEnd)
        );
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(DnsHeader::parse(&[]), Err(ParseError::UnexpectedEnd));
    }

    fn header_with_flags(flags: u16) -> DnsHeader {
        DnsHeader {
            id: 0,
            flags,
            question_count: 0,
            answer_count: 0,
            authority_count: 0,
            additional_count: 0,
        }
    }

    #[test]
    fn standard_query_flags_ask_for_recursion() {
        let header = header_with_flags(0x0100);

        assert!(!header.is_response());
        assert_eq!(header.opcode(), 0);
        assert!(header.recursion_desired());
        assert_eq!(header.response_code(), 0);
    }

    #[test]
    fn nxdomain_response_flags_are_read() {
        let header = header_with_flags(0x8183);

        assert!(header.is_response());
        assert_eq!(header.opcode(), 0);
        assert!(header.recursion_desired());
        assert_eq!(header.response_code(), 3);
    }

    #[test]
    fn opcode_is_read_from_bits_eleven_to_fourteen() {
        let header = header_with_flags(0x2800);

        assert_eq!(header.opcode(), 5);
        assert!(!header.is_response());
        assert!(!header.recursion_desired());
    }

    #[test]
    fn captured_query_asks_for_recursion() {
        let header = DnsHeader::parse(&EXAMPLE_COM_QUERY).expect("captured query should parse");

        assert!(!header.is_response());
        assert!(header.recursion_desired());
    }
}
