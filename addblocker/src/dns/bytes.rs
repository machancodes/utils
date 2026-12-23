use crate::dns::error::ParseError;

pub const U16_LENGTH: usize = 2;

pub fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, ParseError> {
    let end = offset
        .checked_add(U16_LENGTH)
        .ok_or(ParseError::UnexpectedEnd)?;
    let field = bytes.get(offset..end).ok_or(ParseError::UnexpectedEnd)?;
    Ok(u16::from_be_bytes([field[0], field[1]]))
}
