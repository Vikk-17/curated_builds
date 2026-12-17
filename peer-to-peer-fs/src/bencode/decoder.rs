use crate::models::models::DecodeError;

pub struct Decoder;

impl Decoder {
    pub fn decode_integer(bytes: &[u8]) -> Result<i64, DecodeError> {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if first != b'i' || last != b'e' {
            return Err(DecodeError::InvalidDelimeter);
        }
        let bytes = &bytes[1..bytes.len() - 1];
        let number_str = std::str::from_utf8(bytes).map_err(|_| DecodeError::InvalidInteger)?;
        let number = number_str
            .parse::<i64>()
            .map_err(|_| DecodeError::InvalidInteger)?;
        Ok(number)
    }

    /// Format is: <length>:<content>
    pub fn decode_string(bytes: &[u8]) -> Result<Vec<u8>, DecodeError> {
        let del_idx = bytes
            .iter()
            .position(|byte| *byte == b':')
            .ok_or(DecodeError::InvalidDelimeter)?;

        let str_len = std::str::from_utf8(&bytes[0..del_idx])
            .map_err(|_| DecodeError::InvalidString)?
            .parse::<usize>()
            .map_err(|_| DecodeError::InvalidString)?;

        let actual_bytes = &bytes[del_idx + 1..];

        if str_len != actual_bytes.len() {
            return Err(DecodeError::InvalidString)?;
        }

        Ok(actual_bytes.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_integer_positive() {
        let bytes = b"i42e";
        let result = Decoder::decode_integer(bytes).unwrap();
        assert_eq!(result, 42);
    }

    #[test]
    fn test_decode_integer_negative() {
        let bytes = b"i-42e";
        let result = Decoder::decode_integer(bytes).unwrap();
        assert_eq!(result, -42);
    }

    #[test]
    fn test_decode_string() {
        let bytes = b"14:Test Bencoding";
        let result = Decoder::decode_string(bytes).unwrap();
        assert_eq!(result, b"Test Bencoding");
    }

    #[test]
    fn test_decode_string_empty() {
        let result = Decoder::decode_string(b"0:").unwrap();
        assert_eq!(result, Vec::<u8>::new());
    }

    #[test]
    fn test_decode_string_binary() {
        let result = Decoder::decode_string(b"3:\xff\xfe\xfd").unwrap();
        assert_eq!(result, vec![0xff, 0xfe, 0xfd]);
    }

    #[test]
    fn test_decode_string_missing_delimiter() {
        let result = Decoder::decode_string(b"4rust");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_string_length_mismatch() {
        let result = Decoder::decode_string(b"4:abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_string_invalid_length() {
        let result = Decoder::decode_string(b"abc:rust");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_string_empty_input() {
        let result = Decoder::decode_string(b"");
        assert!(result.is_err());
    }
}
