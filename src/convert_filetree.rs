//conv_filetree.rs

use crate::txt2md_converter::CallTxtToMD;
use crate::{cli::FileTypes, marker_calls::CallMarkerSinglePdf};
use crate::pandoc_calls::*;
use crate::pptx2md_calls::CallPptx2MD;
use crate::utils::*;

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::{
    ffi::OsStr,
    io::{self},
    path::{Path, PathBuf},
};

static FILE_TYPES_TO_CONVERT: &[&str] = &["txt", "docx", "pdf", "pptx"];

pub fn walk_dir_tree(start_dir: &Path, ignored_file_types : &[FileTypes], replace: bool) -> io::Result<()> {
    let ignored_str : Vec<String> = ignored_file_types.iter().map(|ft| ft.to_string()).collect();
    let ignored_str : Vec<&str> = ignored_str.iter().map(|ft| ft.as_ref()).collect();
    walk_dir_tree_rec(start_dir, start_dir, &ignored_str, replace)?;
    Ok(())
}

fn walk_dir_tree_rec(start_dir: &Path, root_dir: &Path, ignored_file_types : &[&str], replace: bool) -> io::Result<()> {
    let mut root_dir_iter = std::fs::read_dir(root_dir)?;
    let mut relevant_files: Vec<PathBuf> = Vec::new();
    let mut md_files: HashSet<OsString> = HashSet::new();
    loop {
        match root_dir_iter.next() {
            Some(res_dir) => {
                let next_dir = res_dir?;
                let next_dir_filetype = next_dir.file_type()?;
                let next_dir_path = next_dir.path();
                if next_dir_filetype.is_dir() {
                    walk_dir_tree_rec(&start_dir, &next_dir.path(), ignored_file_types, replace)?;
                } else if next_dir_filetype.is_file(){

                    if check_dir_for_conv_pdf(root_dir, &next_dir_path)?{
                        md_files.insert(next_dir_path.file_stem().unwrap().to_os_string());
                    }

                    if contains_one_of_file_extensions(&next_dir_path, FILE_TYPES_TO_CONVERT)
                       && !contains_one_of_file_extensions(&next_dir_path, ignored_file_types){
                        relevant_files.push(next_dir_path);
                    }
                    else if contains_file_extension(&next_dir_path, "md"){
                        md_files.insert(next_dir_path.file_stem().unwrap().to_os_string());
                    }
                }
            }
            None => break,
        }
    }

    if !replace {
        relevant_files.retain( |f| {
            !md_files.contains(f.file_stem().unwrap())
        })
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

fn check_dir_for_conv_pdf(dir_path: &Path, file: &Path) -> io::Result<bool>{
    if contains_file_extension(file, "pdf"){
        let file_stem = file.file_stem().unwrap();
         let mut dirs = fs::read_dir(dir_path)?;
         while let Some(file) = dirs.next(){
             let file = file?;

             if file.file_type()?.is_dir()
                 && file.path().file_stem().unwrap() == file_stem{
                     fs::read_dir(file.path())?.find(|de| {
                         if let Ok(de) = de{
                             let de_path = de.path();
                             return de_path.is_file() 
                                 && de_path.file_stem().unwrap() == file_stem;
                         }
                         false
                     });
                     return Ok(true);
             }
         }
 
    }
    Ok(false)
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
