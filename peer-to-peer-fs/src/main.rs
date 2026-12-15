mod metainfo;
mod models;

use clap::Parser;
use models::models::Args;
use metainfo::torrent_file::FileGenerator as FG;
use std::path::Path;

fn main() -> Result<(), Box <dyn std::error::Error>> {
    // Need to have the access to the entire Args Struct
    let args = Args::parse();
    // println!("File path: {:?}", args.filepath);
    // if let Some(value) = args.output {
    //     println!("output path: {:?}", value);
    // }
    let pathbuf = args.filepath.clone();
    let metadata = FG::file_metadata(&pathbuf)?;
    println!("Filemetadata: {:?}", metadata);
    let result = FG::split_file(&pathbuf)?;
    Ok(())
}
