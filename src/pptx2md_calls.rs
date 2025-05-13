// ppt2md_calls.rs

use crate::{marker_calls::call_marker_single_pdf2md, utils::FileToMDConverter};

pub struct CallPptx2MD;

impl FileToMDConverter for CallPptx2MD {
    fn call_converter(target_filename: &str, output_filename: &str) {
        call_marker_single_pdf2md(target_filename, output_filename);
    }
}

/**
 * example call: pptx2md Gradle.pptx -o Gradle.md
*/
pub fn call_pptx2md(target_filename: &str, output_filename: &str) {
    std::process::Command::new("pptx2md")
        .arg(target_filename)
        .arg("-o")
        .arg(output_filename)
        .output()
        .expect("Failure executing pptx2md!");
}
