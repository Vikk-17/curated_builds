use crate::models::models::FileMetadata;
use std::fs;
use std::fs::File;
use std::io::Read;
use sha1::Sha1;
use sha1::Digest;
use hex;
use std::path::Path;

// 256 KB
const PIECE_LENGTH: usize = 256 * 1024;

pub struct FileGenerator;

impl FileGenerator {
    /// Accepts a file path
    /// Extract filename
    /// Determine file size
    /// Read the file in chunks
    /// Select a piece length
    /// Return file metadata
    pub fn file_metadata(path: &Path) -> Result<FileMetadata, Box<dyn std::error::Error>> {
        let path = Path::new(path);
        let metadata = fs::metadata(path)?;

        // check for file and reject others
        if !metadata.is_file() {
            return Err("Path is not a regular file".into());
        }

        let filename = path
            .file_name()
            .ok_or("Invalid filename")?
            .to_string_lossy()
            .into_owned();

        let file_metadata = FileMetadata {
            filename,
            filesize: metadata.len(),
            piece_length: PIECE_LENGTH,
        };

        Ok(file_metadata)
    }

    pub fn split_file(path: &Path) -> Result<Vec<String>, Box <dyn std::error::Error>>{
        let path = Path::new(path);
        let metadata = fs::metadata(path)?;

        // check for file and reject others
        if !metadata.is_file() {
            return Err("Path is not a regular file".into());
        }

        let filename = path
            .file_name()
            .ok_or("Invalid filename")?
            .to_string_lossy()
            .into_owned();

        let mut pieces = Vec::new();
        let mut buffer: Vec<u8> = vec![0u8; PIECE_LENGTH];
        let mut f_handler = File::open(filename)?;
        loop {
            // returns the total number of byte read
            let bytes_read = f_handler.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            // hash each bytes
            let hash = Sha1::digest(&buffer[..bytes_read]);
            pieces.push(hex::encode(hash));
        }
        println!("Hashed vector: {:?}", pieces);
        Ok(pieces)
    }

    // pub fn construct_info() {
    //
    // }
}
