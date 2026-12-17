mod bencode;
mod metainfo;
mod models;

use clap::Parser;
use metainfo::torrent_file::FileGenerator as FG;
use models::models::Args;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let fg = FG::new(&args.filepath)?;
    let info = fg.construct_info()?;
    FG::generate_torrent_file(info)?;
    println!("Torrent file generated successfully: test.torrent");
    Ok(())
}
