pub fn to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::to_hex;

    #[test]
    fn empty_slice_gives_empty_string() {
        assert_eq!(to_hex(&[]), "");
    }

    #[test]
    fn single_byte_is_two_lowercase_hex_digits() {
        assert_eq!(to_hex(&[0xab]), "ab");
    }

    #[test]
    fn small_byte_is_padded_with_leading_zero() {
        assert_eq!(to_hex(&[0x0a]), "0a");
    }

    #[test]
    fn multiple_bytes_are_separated_by_spaces() {
        assert_eq!(to_hex(&[0x1a, 0x2b, 0x00, 0xff]), "1a 2b 00 ff");
    }
}
