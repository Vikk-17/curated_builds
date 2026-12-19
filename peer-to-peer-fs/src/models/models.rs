use clap::Parser;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub struct Args {
    pub filepath: PathBuf,

    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub filename: String,
    pub filesize: u64,
    pub piece_length: usize,
}

#[derive(Debug, Clone)]
pub struct Info {
    // maps to a UTF-8 encoded string
    // filename
    pub name: String,
    // maps to the number of bytes
    // in each piece the file is split into
    pub piece_length: usize,
    // a string whose length is a multiple of 20
    // each of which is the SHA1 hash
    pub pieces: Vec<u8>,
    // The length of the file, in bytes
    pub length: u64,
}

#[derive(Debug, PartialEq)]
pub enum Bencode {
    Integer(i64),
    Bytes(Vec<u8>),
    List(Vec<Bencode>),
    Dictionary(BTreeMap<Vec<u8>, Bencode>),
}

#[derive(Debug, Clone)]
pub struct TorrentFileMetadata {
    pub announce: String,
    pub info: Info,
}

#[derive(Debug)]
pub enum DecodeError {
    InvalidInteger,
    InvalidDelimeter,
    InvalidString,
    InvalidBencode,
}
