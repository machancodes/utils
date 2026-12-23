use crate::dns::error::ParseError;

const MAX_NAME_LENGTH: usize = 255;
const LENGTH_BYTE_SIZE: usize = 1;
const ROOT_LABEL_LENGTH: usize = 0;
const LABEL_TYPE_MASK: u8 = 0b1100_0000;
const NORMAL_LABEL_TYPE: u8 = 0b0000_0000;
const COMPRESSION_POINTER_TYPE: u8 = 0b1100_0000;
const LABEL_SEPARATOR: &str = ".";

pub fn read_name(bytes: &[u8], offset: usize) -> Result<(String, usize), ParseError> {
    let mut labels = Vec::new();
    let mut position = offset;

    loop {
        let label_length = read_label_length(bytes, position)?;
        position += LENGTH_BYTE_SIZE;

        if label_length == ROOT_LABEL_LENGTH {
            return Ok((labels.join(LABEL_SEPARATOR), position));
        }

        labels.push(read_label(bytes, position, label_length)?);
        position += label_length;
        ensure_room_for_root_label(position - offset)?;
    }
}

fn read_label_length(bytes: &[u8], position: usize) -> Result<usize, ParseError> {
    let length_byte = *bytes.get(position).ok_or(ParseError::UnexpectedEnd)?;

    match length_byte & LABEL_TYPE_MASK {
        NORMAL_LABEL_TYPE => Ok(usize::from(length_byte)),
        COMPRESSION_POINTER_TYPE => Err(ParseError::CompressedName),
        _ => Err(ParseError::InvalidLabelLength),
    }
}

fn read_label(bytes: &[u8], position: usize, length: usize) -> Result<String, ParseError> {
    let label_bytes = bytes
        .get(position..position + length)
        .ok_or(ParseError::UnexpectedEnd)?;

    if !label_bytes.is_ascii() {
        return Err(ParseError::NonAsciiLabel);
    }

    Ok(label_bytes.iter().map(|&byte| char::from(byte)).collect())
}

fn ensure_room_for_root_label(length_so_far: usize) -> Result<(), ParseError> {
    if length_so_far + LENGTH_BYTE_SIZE > MAX_NAME_LENGTH {
        return Err(ParseError::NameTooLong);
    }
    Ok(())
}
