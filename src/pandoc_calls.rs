// pandoc_calls.rs
//

use std::process::Command;

use crate::utils::FileToMDConverter;

pub struct CallPandoc;

impl FileToMDConverter for CallPandoc {
    fn call_converter(target_filename: &str, output_filename: &str) {
        call_pandoc(target_filename, output_filename);
    }
}

pub struct CallPandocWord2MD;

impl FileToMDConverter for CallPandocWord2MD {
    fn call_converter(target_filename: &str, output_filename: &str) {
        call_pandoc_md2word(target_filename, output_filename);
    }
}

/*
 * uses current directory of process.
 * change to wanted directory with std::env::set_current_dir
 */
pub fn call_pandoc(target_filename: &str, output_filename: &str) {
    let _output = Command::new("pandoc")
        .arg(format!(
            "--lua-filter={}{}",
            BASE_DIR_LUA_FILTERS, "add_two_hard_lines.lua"
        ))
        .arg(target_filename)
        .arg("--to")
        .arg("markdown-fenced_divs-bracketed_spans+soft_line_breaks+hard_line_breaks")
        .arg("--from")
        .arg("commonmark")
        .arg("-o")
        .arg(output_filename)
        .output()
        .expect("failure executing pandoc");
}

//TODO: remove hardcoded base path for lua filter -> set dynamically
static BASE_DIR_LUA_FILTERS: &'static str =
    "/home/sebe/projects/rust_projects/to_md_converter/filters/";

/*
 *
pandoc \
$myfilename.docx \
-t markdown_strict --from docx+styles \
--extract-media='./attachments/$myfilename' \
--lua-filter=$pathtoluafilter.lua \
-o $myfilename.md
 */
pub fn call_pandoc_md2word(target_filename: &str, output_filename: &str) {
    let _output = Command::new("pandoc")
        .arg(format!(
            "--lua-filter={}{}",
            BASE_DIR_LUA_FILTERS, "remove_img_attrs.lua"
        ))
        .arg(target_filename)
        .arg("--to")
        .arg("markdown-fenced_divs-bracketed_spans+hard_line_breaks")
        .arg("--from")
        .arg("docx+styles")
        .arg("--extract-media")
        .arg(format!("attachments/{}.d", target_filename))
        .arg("-o")
        .arg(output_filename)
        .arg(format!(
            "--lua-filter={}{}",
            BASE_DIR_LUA_FILTERS, "remove_img_attrs.lua"
        ))
        .output()
        .expect("failure executing pandoc");
}
