// marker_calls.rs
//

use std::{fs, path::Path, process::Command};

use crate::utils::FileToMDConverter;

pub struct CallMarkerSinglePdf;

impl FileToMDConverter for CallMarkerSinglePdf {
    fn call_converter(target_filename: &str, output_filename: &str) {
        if let Err(e) = call_marker_single_pdf2md(target_filename, output_filename) {
            eprintln!("IO-error occured: {e}");
        }
    }
}

pub fn call_marker_single_pdf2md(
    target_filename: &str,
    output_filename: &str,
) -> std::io::Result<()> {
    let current_dir = std::env::current_dir().unwrap();
    Command::new("marker_single")
        .arg(target_filename)
        .arg("--output_dir")
        .arg(&current_dir)
        .arg("--output_format")
        .arg("markdown")
        .output()
        .expect("Failure executing marker!");

    let outfile_path = Path::new(output_filename);
    let outfile_stem = outfile_path.file_stem().unwrap();
    let from_dir = &current_dir.join(&outfile_stem);
    let from = from_dir.join(outfile_path);
    let to = &current_dir.join(outfile_path);

    // remove meta json file
    let mut meta_file_name = String::from(outfile_stem.to_str().unwrap());
    meta_file_name.push_str("_meta.json");
    fs::remove_file(&from_dir.join(Path::new(&meta_file_name)))?;

    // remove unneeded dir and copy file into base
    // if no other files besides th .md file were generated
    if fs::read_dir(&from_dir).unwrap().count() == 1 {
        println!(
            "Directory created by marker only contains generated MD-file. 
            MD-file will be moved to outer directory and empty directory will be deleted."
        );

        // move generated .md to base dir
        fs::File::create(&to).unwrap();
        fs::copy(&from, &to).unwrap();

        // remove unneeded generated .md file
        fs::remove_file(&from).unwrap();

        // delete created folder and files
        match fs::remove_dir(&from_dir) {
            Ok(()) => {
                //do nothing if ok
            }
            Err(_) => {}
        }
    }
    Ok(())
}
