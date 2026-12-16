 //! Bencode encoder for BitTorrent metainfo.
 //!
 //! This module implements encoding for the four Bencode data types:
 //! integers, byte strings, lists, and dictionaries.
 //!
 //! Dictionary keys are stored in a BTreeMap to maintain
 //! lexicographical ordering, as required by the Bencode format.

use crate::models::models::Bencode;
use std::collections::BTreeMap;

/// Provides functions to encode Bencode values into byte sequences.
///
/// The encoder supports recursive encoding of nested lists and dictionaries.
pub struct Encoder;

impl Encoder {
    /// Encodes a Bencode value based on its variant.
    /// Dispatches the value to the corresponding encoding function.
    /// # Arguments
    /// * `value` - A reference to the Bencode value to encode.
    /// # Returns
    /// A vector containing the encoded bytes.
    pub fn encode(value: &Bencode) -> Vec<u8> {
        match value {
            Bencode::Integer(num) => Self::encode_integer(num),
            Bencode::Bytes(bytes) => Self::encode_bytes(bytes),
            Bencode::List(items) => Self::encode_list(items),
            Bencode::Dictionary(items) => Self::encode_dictionary(items),
        }
    }

    /// Encodes an integer using the Bencode integer format.
    /// Format: `i<number>e`
    /// Example: `20` becomes `i20e`.
    /// # Arguments
    /// * `num` - The integer to encode.
    /// # Returns
    /// A vector containing the encoded integer bytes.
    pub fn encode_integer(num: &i64) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.push(b'i');
        bytes.extend_from_slice(num.to_string().as_bytes());
        bytes.push(b'e');
        bytes
    }

    /// Encodes a byte string using the Bencode byte-string format.
    /// Format: `<length>:<bytes>`
    /// Example: `hello` becomes `5:hello`.
    /// # Arguments
    /// * `s` - A byte slice to encode. It can contain arbitrary binary data.
    /// # Returns
    /// A vector containing the encoded byte string.
    pub fn encode_bytes(s: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(s.len().to_string().as_bytes());
        bytes.push(b':');
        bytes.extend_from_slice(s);
        bytes
    }

    /// Encodes a Bencode list.
    /// Format: `l<encoded elements>e`
    /// Each element is recursively encoded using `encode()`.
    /// # Arguments
    /// * `items` - A slice of Bencode values.
    /// # Returns
    /// A vector containing the encoded list.
    pub fn encode_list(items: &[Bencode]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.push(b'l');
        for item in items {
            bytes.extend_from_slice(&Self::encode(item));
        }
        bytes.push(b'e');
        bytes
    }

    /// Encodes a Bencode dictionary.
    /// Format: `d<key-value pairs>e`
    /// Dictionary keys are encoded as byte strings.
    /// Values are recursively encoded using `encode()`.
    /// # Arguments
    /// * `items` - A BTreeMap containing byte-string keys and Bencode values.
    /// # Returns
    /// A vector containing the encoded dictionary.ry Encoding
    pub fn encode_dictionary(items: &BTreeMap<Vec<u8>, Bencode>) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.push(b'd');
        for (key, value) in items {
            bytes.extend_from_slice(&Self::encode_bytes(key));
            bytes.extend_from_slice(&Self::encode(value));
        }
        bytes.push(b'e');
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integer_encoding_positive() {
        let num = 20_i64;
        let result = Encoder::encode_integer(&num);
        // assert_eq!(result, [105, 50, 48, 101]);
        assert_eq!(result, b"i20e");
    }

    #[test]
    fn test_integer_encoding_negative() {
        let num = -20_i64;
        let result = Encoder::encode_integer(&num);
        // assert_eq!(result, [105, 45, 50, 48, 101]);
        assert_eq!(result, b"i-20e");
    }

    #[test]
    fn test_string_encoding() {
        let input = "Test Bencoding";
        let result = Encoder::encode_bytes(input.as_bytes());
        // assert_eq!(result, [49, 52, 58, 84, 101, 115, 116, 32, 66, 101, 110, 99, 111, 100, 105, 110, 103]);
        assert_eq!(result, b"14:Test Bencoding");
    }

    #[test]
    fn test_list_encoding() {
        let items = vec![
            Bencode::Integer(42),
            Bencode::Bytes(b"Test Bencoding".to_vec()),
            Bencode::Integer(20),
        ];
        let result = Encoder::encode_list(&items);
        assert_eq!(result, b"li42e14:Test Bencodingi20ee");
    }

    #[test]
    fn test_nested_list_encoding() {
        let items = vec![
            Bencode::Integer(10),
            Bencode::List(vec![
                Bencode::Integer(20),
            ]),
        ];
        let result = Encoder::encode_list(&items);
        assert_eq!(result, b"li10eli20eee");
    }

    #[test]
    fn test_empty_dictionary() {
        let dict = BTreeMap::new();
        let result = Encoder::encode_dictionary(&dict);
        assert_eq!(result, b"de");
    }

    #[test]
    fn test_dictionary_multiple_entries() {
        let mut dict = BTreeMap::new();
        dict.insert(
            b"name".to_vec(),
            Bencode::Bytes(b"file.txt".to_vec()),
        );
        dict.insert(
            b"length".to_vec(),
            Bencode::Integer(100),
        );
        let result = Encoder::encode_dictionary(&dict);
        assert_eq!(result, b"d6:lengthi100e4:name8:file.txte");
    }

    #[test]
    fn test_dictionary_integer_value() {
        let mut dict = BTreeMap::new();
        dict.insert(
            b"length".to_vec(),
            Bencode::Integer(100),
        );
        let result = Encoder::encode_dictionary(&dict);
        assert_eq!(result, b"d6:lengthi100ee");
    }

    #[test]
    fn test_dictionary_with_list_value() {
        let mut dict = BTreeMap::new();
        dict.insert(
            b"pieces".to_vec(),
            Bencode::List(vec![
                Bencode::Bytes(b"abc".to_vec()),
                Bencode::Integer(42),
            ]),
        );
        let result = Encoder::encode_dictionary(&dict);
        assert_eq!(result, b"d6:piecesl3:abci42eee");
    }

    #[test]
    fn test_nested_dictionary() {
        let mut info = BTreeMap::new();
        info.insert(
            b"name".to_vec(),
            Bencode::Bytes(b"file.txt".to_vec()),
        );
        info.insert(
            b"length".to_vec(),
            Bencode::Integer(100),
        );
        let mut root = BTreeMap::new();
        root.insert(
            b"info".to_vec(),
            Bencode::Dictionary(info),
        );
        let result = Encoder::encode_dictionary(&root);
        assert_eq!(
            result,
            b"d4:infod6:lengthi100e4:name8:file.txtee"
        );
    }
}
