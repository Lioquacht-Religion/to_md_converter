// cli.rs

use std::{fmt::Display, io, path::PathBuf};

use clap::{Args as ClapArgs, Parser, Subcommand};

use crate::{convert_filetree::*, copy_mdfiles::*};

//TODO:
// - relative paths for media attachements
// - creating copy of directory at another location with only .md-files for docusaurus
// - usage of lua-filters

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

impl Cli {
    pub fn run(&self) -> io::Result<()> {
        match &self.command {
            Commands::ConvertFiletree(args) => {
                println!(
                    "starting to convert .txt and .docx and .pdf and .pptx files to .md files."
                );

                let excl_fts = &args
                    .ignored_files_types
                    .iter()
                    .map(|ft| ft.to_string())
                    .collect::<Vec<String>>()
                    .as_slice()
                    .join(", ");

                println!("Excluded are the file types: [{}]", excl_fts);
                walk_dir_tree(&args.root_dir, &args.ignored_files_types, args.replace)?;
            }
            Commands::MoveMDFiletree(args) => {
                move_mdfiletree(&args.source_base_dir, &args.target_base_dir)?;
            }
        }

        Ok(())
    }
}

#[derive(Subcommand)]
enum Commands {
    ConvertFiletree(ConvFiletreeArgs),
    MoveMDFiletree(MoveMDFiletreeArgs),
}

#[derive(ClapArgs)]
struct ConvFiletreeArgs {
    root_dir: PathBuf,
    ignored_files_types: Vec<FileTypes>,
    #[arg(short, long)]
    replace: bool,
}

#[derive(clap::ValueEnum, Clone, Copy)]
pub enum FileTypes {
    Txt,
    Docx,
    Pdf,
    Pptx,
}

impl Display for FileTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileTypes::Txt => write!(f, "txt"),
            FileTypes::Docx => write!(f, "docx"),
            FileTypes::Pdf => write!(f, "pdf"),
            FileTypes::Pptx => write!(f, "pptx"),
        }
    }
}

#[derive(ClapArgs)]
struct MoveMDFiletreeArgs {
    source_base_dir: PathBuf,
    target_base_dir: PathBuf,
}
