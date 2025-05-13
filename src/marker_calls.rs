// marker_calls.rs
//

use std::process::Command;

use crate::utils::FileToMDConverter;

pub struct CallMarkerSinglePdf;

impl FileToMDConverter for CallMarkerSinglePdf {
    fn call_converter(target_filename: &str, output_filename: &str) {
        call_marker_single_pdf2md(target_filename, output_filename);
    }
}

pub fn call_marker_single_pdf2md(target_filename: &str, output_filename: &str) {
    Command::new("marker_single")
        .arg(target_filename)
        .arg("--output_dir")
        .arg(output_filename)
        .arg("--output_format")
        .arg("markdown")
        .output()
        .expect("Failure executing marker!");
}
