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

#[cfg(test)]
mod tests {
    use super::read_name;
    use crate::dns::error::ParseError;

    const EXAMPLE_COM: [u8; 13] = [
        0x07, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 0x03, b'c', b'o', b'm', 0x00,
    ];

    fn encode_name(labels: &[&str]) -> Vec<u8> {
        let mut encoded = Vec::new();
        for label in labels {
            encoded.push(label.len() as u8);
            encoded.extend_from_slice(label.as_bytes());
        }
        encoded.push(0);
        encoded
    }

    #[test]
    fn reads_example_com_and_returns_offset_after_it() {
        assert_eq!(
            read_name(&EXAMPLE_COM, 0),
            Ok(("example.com".to_string(), 13))
        );
    }

    #[test]
    fn reads_root_name_as_empty_string() {
        assert_eq!(read_name(&[0x00], 0), Ok((String::new(), 1)));
    }

    #[test]
    fn reads_name_starting_at_an_offset() {
        let mut packet = vec![0xff; 12];
        packet.extend_from_slice(&EXAMPLE_COM);
        packet.extend_from_slice(&[0x00, 0x01]);

        assert_eq!(read_name(&packet, 12), Ok(("example.com".to_string(), 25)));
    }

    #[test]
    fn reads_name_with_many_labels() {
        let encoded = encode_name(&["ads", "tracker", "example", "com"]);

        assert_eq!(
            read_name(&encoded, 0),
            Ok(("ads.tracker.example.com".to_string(), encoded.len()))
        );
    }

    #[test]
    fn rejects_label_running_past_the_end() {
        assert_eq!(
            read_name(&EXAMPLE_COM[..5], 0),
            Err(ParseError::UnexpectedEnd)
        );
    }

    #[test]
    fn rejects_name_missing_its_root_label() {
        assert_eq!(
            read_name(&EXAMPLE_COM[..12], 0),
            Err(ParseError::UnexpectedEnd)
        );
    }

    #[test]
    fn rejects_offset_past_the_end() {
        assert_eq!(read_name(&EXAMPLE_COM, 13), Err(ParseError::UnexpectedEnd));
    }

    #[test]
    fn accepts_name_of_exactly_255_bytes() {
        let long_label = "a".repeat(63);
        let last_label = "b".repeat(61);
        let encoded = encode_name(&[&long_label, &long_label, &long_label, &last_label]);

        assert_eq!(encoded.len(), 255);
        assert_eq!(read_name(&encoded, 0).map(|(_, end)| end), Ok(255));
    }

    #[test]
    fn rejects_name_longer_than_255_bytes() {
        let long_label = "a".repeat(63);
        let encoded = encode_name(&[&long_label, &long_label, &long_label, &long_label]);

        assert_eq!(read_name(&encoded, 0), Err(ParseError::NameTooLong));
    }

    #[test]
    fn rejects_compression_pointer() {
        assert_eq!(read_name(&[0xc0, 0x0c], 0), Err(ParseError::CompressedName));
    }

    #[test]
    fn rejects_compression_pointer_after_a_label() {
        let packet = [0x03, b'w', b'w', b'w', 0xc0, 0x0c];

        assert_eq!(read_name(&packet, 0), Err(ParseError::CompressedName));
    }

    #[test]
    fn rejects_reserved_label_type() {
        assert_eq!(
            read_name(&[0x40, b'a', 0x00], 0),
            Err(ParseError::InvalidLabelLength)
        );
    }

    #[test]
    fn rejects_non_ascii_label() {
        assert_eq!(
            read_name(&[0x02, 0xc3, 0xa9, 0x00], 0),
            Err(ParseError::NonAsciiLabel)
        );
    }
}
