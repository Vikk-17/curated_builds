//! Bencode decoder module.
//!
//! This module provides functions for decoding Bencode-encoded data
//! into Rust data types.
//!
//! Bencode supports four data types:
//! - Integers
//! - Byte strings
//! - Lists
//! - Dictionaries
//!
//! The decoder currently supports integers and byte strings.
//! Lists and dictionaries will be implemented in subsequent stages.
//!
//! Decoding functions return `Result` to handle malformed input
//! without panicking.
//!
//! Byte strings are represented as `Vec<u8>` to preserve arbitrary
//! binary data without requiring valid UTF-8.

use crate::models::models::{Bencode, DecodeError};
use std::collections::BTreeMap;

pub struct Decoder;

impl Decoder {
    /// Decodes a Bencode-encoded byte slice into a Rust `Bencode` value.
    ///
    /// This function acts as the entry point for decoding. It examines the
    /// first byte of the input to determine which Bencode data type is
    /// being decoded and delegates the operation to the corresponding
    /// decoding function.
    ///
    /// Supported data types:
    /// - Integers
    /// - Byte strings
    /// - Lists
    /// - Dictionaries
    ///
    /// # Arguments
    ///
    /// * `bytes` - A byte slice containing Bencode-encoded data.
    ///
    /// # Returns
    ///
    /// * `Ok((Bencode, usize))` - The decoded value and the number of bytes consumed.
    /// * `Err(DecodeError)` - If the input is empty or contains invalid Bencode.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let bytes = b"i42e";
    /// let result = Decoder::decode(bytes).unwrap();
    ///
    /// assert_eq!(result.0, Bencode::Integer(42));
    /// assert_eq!(result.1, 4);
    /// ```
    pub fn decode(bytes: &[u8]) -> Result<(Bencode, usize), DecodeError> {
        if bytes.is_empty() {
            return Err(DecodeError::InvalidDelimeter);
        }
        match bytes[0] {
            b'i' => Self::decode_integer(bytes),
            b'0'..=b'9' => Self::decode_string(bytes),
            b'l' => Self::decode_list(bytes),
            b'd' => Self::decode_dictionary(bytes),
            _ => Err(DecodeError::InvalidBencode),
        }
    }
    /// Decodes a Bencode-encoded integer into a `Bencode::Integer` value.
    ///
    /// A Bencode integer follows the format `i<number>e`, where `i`
    /// marks the beginning and `e` marks the end of the integer.
    ///
    /// The decoded integer is represented as an `i64`.
    ///
    /// # Arguments
    ///
    /// * `bytes` - A byte slice containing the encoded integer.
    ///
    /// # Returns
    ///
    /// * `Ok((Bencode::Integer, usize))` - The decoded integer and the number
    ///   of bytes consumed.
    /// * `Err(DecodeError)` - If the delimiters are invalid, the integer
    ///   cannot be parsed, or the value exceeds the supported integer range.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let positive = Decoder::decode_integer(b"i42e").unwrap();
    /// assert_eq!(positive.0, Bencode::Integer(42));
    /// assert_eq!(positive.1, 4);
    ///
    /// let negative = Decoder::decode_integer(b"i-7e").unwrap();
    /// assert_eq!(negative.0, Bencode::Integer(-7));
    ///
    /// let zero = Decoder::decode_integer(b"i0e").unwrap();
    /// assert_eq!(zero.0, Bencode::Integer(0));
    /// ```
    pub fn decode_integer(bytes: &[u8]) -> Result<(Bencode, usize), DecodeError> {
        if bytes.is_empty() {
            return Err(DecodeError::InvalidDelimeter);
        }
        let start = bytes[0];
        if start != b'i' {
            return Err(DecodeError::InvalidDelimeter);
        }
        let end = bytes
            .iter()
            .position(|b| *b == b'e')
            .ok_or(DecodeError::InvalidInteger)?;
        let cosumed = end + 1;
        // suppose both the i and e has been count after validation
        let bytes = &bytes[1..end];
        let number_str = std::str::from_utf8(bytes).map_err(|_| DecodeError::InvalidInteger)?;
        let number = number_str
            .parse::<i64>()
            .map_err(|_| DecodeError::InvalidInteger)?;
        Ok((Bencode::Integer(number), cosumed))
    }

    /// Decodes a Bencode-encoded byte string into a `Bencode::Bytes` value.
    ///
    /// A Bencode byte string follows the format `<length>:<content>`,
    /// where the length specifies the number of bytes in the content.
    ///
    /// The decoded content is stored as `Vec<u8>` to preserve arbitrary
    /// binary data without requiring valid UTF-8.
    ///
    /// # Arguments
    ///
    /// * `bytes` - A byte slice containing the encoded byte string.
    ///
    /// # Returns
    ///
    /// * `Ok((Bencode::Bytes, usize))` - The decoded byte string and the
    ///   number of bytes consumed.
    /// * `Err(DecodeError)` - If the length prefix is invalid, the delimiter
    ///   is missing, or the input does not contain the declared number
    ///   of bytes.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let result = Decoder::decode_string(b"4:rust").unwrap();
    ///
    /// assert_eq!(result.0, Bencode::Bytes(b"rust".to_vec()));
    /// assert_eq!(result.1, 6);
    ///
    /// let empty = Decoder::decode_string(b"0:").unwrap();
    /// assert_eq!(empty.0, Bencode::Bytes(Vec::new()));
    /// assert_eq!(empty.1, 2);
    ///
    /// let binary = Decoder::decode_string(b"3:\\xff\\xfe\\xfd").unwrap();
    /// assert_eq!(binary.0, Bencode::Bytes(vec![0xff, 0xfe, 0xfd]));
    /// ```
    pub fn decode_string(bytes: &[u8]) -> Result<(Bencode, usize), DecodeError> {
        if bytes.is_empty() {
            return Err(DecodeError::InvalidDelimeter);
        }
        let del_idx = bytes
            .iter()
            .position(|byte| *byte == b':')
            .ok_or(DecodeError::InvalidDelimeter)?;
        let str_len = std::str::from_utf8(&bytes[0..del_idx])
            .map_err(|_| DecodeError::InvalidString)?
            .parse::<usize>()
            .map_err(|_| DecodeError::InvalidString)?;

        let payload_start = del_idx + 1;
        let payload_end = payload_start + str_len;

        if payload_end > bytes.len() {
            return Err(DecodeError::InvalidString);
        }

        let actual_bytes = &bytes[payload_start..payload_end];
        let consumed = payload_end;

        if str_len != actual_bytes.len() {
            return Err(DecodeError::InvalidString);
        }

        Ok((Bencode::Bytes(actual_bytes.to_vec()), consumed))
    }

    /// Decodes a Bencode-encoded list into a `Bencode::List` value.
    ///
    /// A Bencode list follows the format `l<elements>e`, where `l`
    /// marks the beginning and `e` marks the end of the list.
    ///
    /// Each element is decoded recursively using the general `decode`
    /// function, allowing lists to contain integers, byte strings,
    /// dictionaries, and other lists.
    ///
    /// # Arguments
    ///
    /// * `bytes` - A byte slice containing the encoded list.
    ///
    /// # Returns
    ///
    /// * `Ok((Bencode::List, usize))` - The decoded list and the number
    ///   of bytes consumed.
    /// * `Err(DecodeError)` - If the list delimiters are invalid or
    ///   any element cannot be decoded.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let result = Decoder::decode_list(b"l4:rusti42ee").unwrap();
    ///
    /// assert_eq!(
    ///     result.0,
    ///     Bencode::List(vec![
    ///         Bencode::Bytes(b"rust".to_vec()),
    ///         Bencode::Integer(42),
    ///     ])
    /// );
    ///
    /// assert_eq!(result.1, 12);
    ///
    /// let nested = Decoder::decode_list(b"l4:rustli7ei8eee").unwrap();
    ///
    /// assert_eq!(
    ///     nested.0,
    ///     Bencode::List(vec![
    ///         Bencode::Bytes(b"rust".to_vec()),
    ///         Bencode::List(vec![
    ///             Bencode::Integer(7),
    ///             Bencode::Integer(8),
    ///         ]),
    ///     ])
    /// );
    /// ```
    pub fn decode_list(bytes: &[u8]) -> Result<(Bencode, usize), DecodeError> {
        if bytes.is_empty() || bytes[0] != b'l' {
            return Err(DecodeError::InvalidDelimeter);
        }
        let mut cursor = 1;
        let mut item: Vec<Bencode> = Vec::new();
        while cursor < bytes.len() {
            if bytes[cursor] == b'e' {
                cursor += 1;
                return Ok((Bencode::List(item), cursor));
            }
            let (value, consumed) = Self::decode(&bytes[cursor..])?;
            item.push(value);
            cursor += consumed;
        }
        Err(DecodeError::InvalidDelimeter)
    }

    /// Decodes a Bencode-encoded dictionary into a `Bencode::Dictionary` value.
    ///
    /// A Bencode dictionary follows the format `d<key-value pairs>e`,
    /// where `d` marks the beginning and `e` marks the end of the dictionary.
    ///
    /// Each dictionary key must be a byte string. Its corresponding value
    /// can be any supported Bencode data type and is decoded recursively
    /// using the general `decode` function.
    ///
    /// Dictionary entries are stored in a `BTreeMap`, which maintains
    /// lexicographical ordering of keys.
    ///
    /// # Arguments
    ///
    /// * `bytes` - A byte slice containing the encoded dictionary.
    ///
    /// # Returns
    ///
    /// * `Ok((Bencode::Dictionary, usize))` - The decoded dictionary and
    ///   the number of bytes consumed.
    /// * `Err(DecodeError)` - If the dictionary delimiters are invalid,
    ///   a key cannot be decoded as a byte string, or a value cannot
    ///   be decoded.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let result = Decoder::decode_dictionary(
    ///     b"d3:agei25e4:name4:Vikke"
    /// ).unwrap();
    ///
    /// assert_eq!(
    ///     result.0,
    ///     Bencode::Dictionary(BTreeMap::from([
    ///         (b"age".to_vec(), Bencode::Integer(25)),
    ///         (b"name".to_vec(), Bencode::Bytes(b"Vikke".to_vec())),
    ///     ]))
    /// );
    ///
    /// let nested = Decoder::decode_dictionary(
    ///     b"d5:innerd3:agei25eee"
    /// ).unwrap();
    ///
    /// assert_eq!(
    ///     nested.0,
    ///     Bencode::Dictionary(BTreeMap::from([
    ///         (
    ///             b"inner".to_vec(),
    ///             Bencode::Dictionary(BTreeMap::from([
    ///                 (b"age".to_vec(), Bencode::Integer(25)),
    ///             ])),
    ///         ),
    ///     ]))
    /// );
    /// ```
    pub fn decode_dictionary(bytes: &[u8]) -> Result<(Bencode, usize), DecodeError> {
        if bytes.is_empty() || bytes[0] != b'd' {
            return Err(DecodeError::InvalidDelimeter);
        }
        let mut cursor = 1;
        let mut item = BTreeMap::new();
        while cursor < bytes.len() {
            if bytes[cursor] == b'e' {
                cursor += 1;
                return Ok((Bencode::Dictionary(item), cursor));
            }
            let (key_value, consumed) = Self::decode_string(&bytes[cursor..])?;
            let key = match key_value {
                Bencode::Bytes(bytes) => bytes,
                _ => return Err(DecodeError::InvalidString),
            };
            cursor += consumed;
            let (value, consumed) = Self::decode(&bytes[cursor..])?;
            item.insert(key, value);
            cursor += consumed;
        }
        Err(DecodeError::InvalidDelimeter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_integer_positive() {
        let bytes = b"i42e";
        let result = Decoder::decode_integer(bytes).unwrap();
        assert_eq!(result.0, Bencode::Integer(42));
    }

    #[test]
    fn test_decode_integer_negative() {
        let bytes = b"i-42e";
        let result = Decoder::decode_integer(bytes).unwrap();
        assert_eq!(result.0, Bencode::Integer(-42));
    }

    #[test]
    fn test_decode_string() {
        let bytes = b"14:Test Bencoding";
        let result = Decoder::decode_string(bytes).unwrap();
        assert_eq!(result.0, Bencode::Bytes(b"Test Bencoding".to_vec()));
    }

    #[test]
    fn test_decode_string_empty() {
        let result = Decoder::decode_string(b"0:").unwrap();
        assert_eq!(result.0, Bencode::Bytes(Vec::<u8>::new()));
    }

    #[test]
    fn test_decode_string_binary() {
        let result = Decoder::decode_string(b"3:\xff\xfe\xfd").unwrap();
        assert_eq!(result.0, Bencode::Bytes(vec![0xff, 0xfe, 0xfd]));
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

    #[test]
    fn test_decode_list() {
        let result = Decoder::decode_list(b"l4:rusti42ee").unwrap();
        assert_eq!(
            result.0,
            Bencode::List(vec![Bencode::Bytes(b"rust".to_vec()), Bencode::Integer(42),])
        );
        assert_eq!(result.1, 12);
    }

    #[test]
    fn test_decode_empty_list() {
        let result = Decoder::decode_list(b"le").unwrap();

        assert_eq!(result.0, Bencode::List(vec![]));
        assert_eq!(result.1, 2);
    }

    #[test]
    fn test_decode_list_of_strings() {
        let result = Decoder::decode_list(b"l4:rust5:helloe").unwrap();

        assert_eq!(
            result.0,
            Bencode::List(vec![
                Bencode::Bytes(b"rust".to_vec()),
                Bencode::Bytes(b"hello".to_vec()),
            ])
        );
        assert_eq!(result.1, 15);
    }

    #[test]
    fn test_decode_list_of_integers() {
        let result = Decoder::decode_list(b"li1ei42ei100ee").unwrap();

        assert_eq!(
            result.0,
            Bencode::List(vec![
                Bencode::Integer(1),
                Bencode::Integer(42),
                Bencode::Integer(100),
            ])
        );
        assert_eq!(result.1, 14);
    }

    #[test]
    fn test_decode_mixed_list() {
        let result = Decoder::decode_list(b"l4:rusti42e5:helloe").unwrap();

        assert_eq!(
            result.0,
            Bencode::List(vec![
                Bencode::Bytes(b"rust".to_vec()),
                Bencode::Integer(42),
                Bencode::Bytes(b"hello".to_vec()),
            ])
        );
        assert_eq!(result.1, 19);
    }

    #[test]
    fn test_decode_nested_list() {
        let result = Decoder::decode_list(b"l4:rustli7ei8eee").unwrap();

        assert_eq!(
            result.0,
            Bencode::List(vec![
                Bencode::Bytes(b"rust".to_vec()),
                Bencode::List(vec![Bencode::Integer(7), Bencode::Integer(8),]),
            ])
        );
        assert_eq!(result.1, 16);
    }

    #[test]
    fn test_decode_list_missing_ending() {
        let result = Decoder::decode_list(b"l4:rusti42e");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_list_invalid_prefix() {
        let result = Decoder::decode_list(b"x4:rusti42ee");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_list_invalid_element() {
        let result = Decoder::decode_list(b"l?e");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_dictionary() {
        let result = Decoder::decode_dictionary(b"de").unwrap();
        assert_eq!(result.0, Bencode::Dictionary(BTreeMap::new()));
        assert_eq!(result.1, 2);
    }

    #[test]
    fn test_decode_dictionary_string_value() {
        let result = Decoder::decode_dictionary(b"d4:name4:Vikke").unwrap();
        assert_eq!(
            result.0,
            Bencode::Dictionary(BTreeMap::from([(
                b"name".to_vec(),
                Bencode::Bytes(b"Vikk".to_vec())
            ),]))
        );
        assert_eq!(result.1, 14);
    }

    #[test]
    fn test_decode_dictionary_integer_value() {
        let result = Decoder::decode_dictionary(b"d3:agei25ee").unwrap();
        assert_eq!(
            result.0,
            Bencode::Dictionary(BTreeMap::from([(b"age".to_vec(), Bencode::Integer(25)),]))
        );
        assert_eq!(result.1, 11);
    }

    #[test]
    fn test_decode_dictionary_mixed_values() {
        let result = Decoder::decode_dictionary(b"d3:agei25e4:name4:Vikke").unwrap();
        assert_eq!(
            result.0,
            Bencode::Dictionary(BTreeMap::from([
                (b"age".to_vec(), Bencode::Integer(25)),
                (b"name".to_vec(), Bencode::Bytes(b"Vikk".to_vec())),
            ]))
        );
        assert_eq!(result.1, 23);
    }

    #[test]
    fn test_decode_dictionary_with_list_value() {
        let result = Decoder::decode_dictionary(b"d4:numsli1ei2ei3eee").unwrap();

        assert_eq!(
            result.0,
            Bencode::Dictionary(BTreeMap::from([(
                b"nums".to_vec(),
                Bencode::List(vec![
                    Bencode::Integer(1),
                    Bencode::Integer(2),
                    Bencode::Integer(3),
                ]),
            ),]))
        );

        assert_eq!(result.1, 19);
    }

    #[test]
    fn test_decode_nested_dictionary() {
        let result = Decoder::decode_dictionary(b"d5:innerd3:agei25eee").unwrap();
        assert_eq!(
            result.0,
            Bencode::Dictionary(BTreeMap::from([(
                b"inner".to_vec(),
                Bencode::Dictionary(BTreeMap::from([(b"age".to_vec(), Bencode::Integer(25)),])),
            ),]))
        );
        assert_eq!(result.1, 20);
    }

    #[test]
    fn test_decode_dictionary_missing_ending() {
        let result = Decoder::decode_dictionary(b"d3:agei25e");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_dictionary_invalid_prefix() {
        let result = Decoder::decode_dictionary(b"x3:agei25ee");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_dictionary_invalid_key() {
        let result = Decoder::decode_dictionary(b"di42e3:agee");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_dictionary_missing_value() {
        let result = Decoder::decode_dictionary(b"d3:agee");
        assert!(result.is_err());
    }
}
