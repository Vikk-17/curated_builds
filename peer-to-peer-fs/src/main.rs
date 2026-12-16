mod bencode;
mod metainfo;
mod models;

use clap::Parser;
use metainfo::torrent_file::FileGenerator as FG;
use models::models::Args;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Need to have the access to the entire Args Struct
    let args = Args::parse();
    let pathbuf = args.filepath.clone();
    let fg = FG::new(&pathbuf)?;
    let result = fg.split_file()?;
    let info = fg.construct_info()?;
    println!("Result: {:?}", result);
    Ok(())
}
