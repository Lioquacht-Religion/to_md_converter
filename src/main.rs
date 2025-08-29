use std::io::{self};
use to_md_converter::cli::Cli;

use clap::Parser;

//TODO:
// - relative paths for media attachements
// - creating copy of directory at another location with only .md-files for docusaurus
// - usage of lua-filters

fn main() -> io::Result<()> {
    let cli : Vec<u32>= Cli::parse();
    cli.run()?;

    Ok(())
}

