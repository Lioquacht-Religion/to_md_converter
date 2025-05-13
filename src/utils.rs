// utils.rs
//

use std::{
    ffi::OsStr,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

pub trait FileToMDConverter {
    fn call_converter(target_filename: &str, output_filename: &str);
}

pub fn cd_stepback_path(path_to_stepback: &Path) -> Option<PathBuf> {
    let mut step_back_path = PathBuf::new();
    path_to_stepback
        .iter()
        .for_each(|_comp| step_back_path.push("../"));
    if path_to_stepback == PathBuf::from(".") {
        println!("path is just: .");
        None
    } else {
        step_back_path.pop();
        Some(step_back_path)
    }
}

pub fn set_diff_file_extension(
    filename: &OsStr,
    strip_old_extension: &str,
    new_extension: &str,
) -> io::Result<Option<String>> {
    if let Some(filename) = filename.to_str() {
        if let Some(filename) = filename.strip_suffix(strip_old_extension) {
            return Ok(Some(format!("{}{}", filename, new_extension)));
        }
        return Ok(None);
    } else {
        return io::Result::Err(ErrorKind::Other.into());
    }
}

pub fn contains_file_extension(filepath: &Path, extension: &str) -> bool {
    if let Some(ext_cmp) = filepath.extension() {
        ext_cmp == extension
    } else {
        false
    }
}

pub fn contains_one_of_file_extensions(filepath: &Path, extensions: &[&str]) -> bool {
    for ext in extensions.iter() {
        if contains_file_extension(filepath, ext) {
            return true;
        }
    }
    false
}
