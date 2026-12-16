use crate::models::models::{FileMetadata, Info};
use hex;
use sha1::{Digest, Sha1};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
};

// 256 KB
const PIECE_LENGTH: usize = 256 * 1024;

#[derive(Debug)]
pub struct FileGenerator {
    pub file_metadata: FileMetadata,
}

impl FileGenerator {
    /// Accepts a file path
    /// Extract filename
    /// Determine file size
    /// Read the file in chunks
    /// Select a piece length
    /// Return file metadata
    pub fn new(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let path = Path::new(path);
        let metadata = fs::metadata(path)?;
        if !metadata.is_file() {
            return Err("Path is not regular file".into());
        }
        // get the filename
        let filename = path
            .file_name()
            .ok_or("Invalid filename")?
            .to_string_lossy()
            .into_owned();

        let filesize = metadata.len();
        let file_metadata = FileMetadata {
            filename,
            filesize,
            piece_length: PIECE_LENGTH,
        };
        Ok(Self { file_metadata })
    }

    /// Read from file using a buffer
    /// Hash each pieces until the end of the file
    /// Returns Array of bytes: Vec<u8>
    pub fn split_file(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut pieces = Vec::new();
        let mut buffer: Vec<u8> = vec![0u8; PIECE_LENGTH];
        let mut f_handler = File::open(self.file_metadata.filename.clone())?;
        loop {
            // returns the total number of byte read
            let bytes_read = f_handler.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            // hash each bytes
            let hash = Sha1::digest(&buffer[..bytes_read]);
            // println!("Hash: {:?}", hash);
            // extend into a single Vec<u8>
            pieces.extend_from_slice(&hash);
            // hex::encode allows for LowerHex conversion: confirm this
            // pieces.push(hex::encode(hash));
        }
        Ok(pieces)
    }

    pub fn construct_info(&self) -> Result<Info, Box<dyn std::error::Error>> {
        let file_metadata = self.file_metadata.clone();
        let pieces = self.split_file()?;
        let info_dict = Info {
            name: file_metadata.filename.clone(),
            piece_length: PIECE_LENGTH,
            pieces,
            length: file_metadata.filesize,
        };
        println!("Info: {:?}", info_dict);
        Ok(info_dict)
    }
}
