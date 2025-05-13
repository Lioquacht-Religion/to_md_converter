//conv_filetree.rs

use crate::txt2md_converter::CallTxtToMD;
use crate::{cli::FileTypes, marker_calls::CallMarkerSinglePdf};
use crate::pandoc_calls::*;
use crate::pptx2md_calls::CallPptx2MD;
use crate::utils::*;

use std::{
    ffi::OsStr,
    io::{self},
    path::{Path, PathBuf},
};

static FILE_TYPES_TO_CONVERT: &[&str] = &["txt", "docx", "pdf", "pptx"];

pub fn walk_dir_tree(start_dir: &Path, ignored_file_types : &[FileTypes]) -> io::Result<()> {
    let ignored_str : Vec<String> = ignored_file_types.iter().map(|ft| ft.to_string()).collect();
    let ignored_str : Vec<&str> = ignored_str.iter().map(|ft| ft.as_ref()).collect();
    walk_dir_tree_rec(start_dir, start_dir, &ignored_str)?;
    Ok(())
}

fn walk_dir_tree_rec(start_dir: &Path, root_dir: &Path, ignored_file_types : &[&str]) -> io::Result<()> {
    let mut root_dir_iter = std::fs::read_dir(root_dir)?;
    let mut relevant_files: Vec<PathBuf> = Vec::new();
    loop {
        match root_dir_iter.next() {
            Some(res_dir) => {
                let next_dir = res_dir?;
                let next_dir_filetype = next_dir.file_type()?;
                let next_dir_path = next_dir.path();
                if next_dir_filetype.is_dir() {
                    walk_dir_tree_rec(&start_dir, &next_dir.path(), ignored_file_types)?;
                } else if next_dir_filetype.is_file()
                    && contains_one_of_file_extensions(&next_dir_path, FILE_TYPES_TO_CONVERT)
                    && !contains_one_of_file_extensions(&next_dir_path, ignored_file_types)
                {
                    relevant_files.push(next_dir_path);
                }
            }
            None => break,
        }
    }

    relevant_files
        .iter()
        .for_each(|path| println!("{}", path.to_str().unwrap()));
    for path in relevant_files.iter() {
        if let Some(old_filename) = path.file_name() {
            if contains_file_extension(path, "txt") {
                convert_file::<CallTxtToMD>(path, old_filename, "txt")?;
            } else if contains_file_extension(path, "docx") {
                convert_file::<CallPandocWord2MD>(path, old_filename, "docx")?;
            } else if contains_file_extension(path, "pdf") {
                convert_file::<CallMarkerSinglePdf>(path, old_filename, "pdf")?;
            } else if contains_file_extension(path, "pptx") {
                convert_file::<CallPptx2MD>(path, old_filename, "pptx")?;
            }
        }
    }

    Ok(())
}

fn convert_file<C: FileToMDConverter>(
    path: &Path,
    old_filename: &OsStr,
    new_file_ending: &str,
) -> io::Result<()> {
    let new_filename = set_diff_file_extension(old_filename, new_file_ending, "md")?.unwrap();
    let mut cur_dir = path.to_path_buf();
    cur_dir.pop();
    let step_back_path = cd_stepback_path(&cur_dir);

    std::env::set_current_dir(&cur_dir)?;
    C::call_converter(old_filename.to_str().unwrap(), &new_filename);
    if let Some(step_back_path) = step_back_path {
        std::env::set_current_dir(&step_back_path)?;
    }
    Ok(())
}
