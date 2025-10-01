//build.rs

use std::env;
use std::fs;
use std::io;
use std::path::Path;

fn main() {
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let filters_src_dir = Path::join(&env::current_dir().unwrap(), "filters");
    let dest_path = Path::new(&out_dir).join("filters");

    fs::create_dir_all(&dest_path).unwrap();
    fs::remove_dir_all(&dest_path).unwrap();

    copy_dir(&filters_src_dir, &dest_path).unwrap();

    //println!("cargo::rerun-if-changed=build.rs");
    //println!("cargo::rerun-if-changed=filters");
}

fn copy_dir(src_dir: &Path, dest_dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dest_dir).unwrap();
    if src_dir.is_dir() {
        for entry in fs::read_dir(src_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let next_dir_dest = &dest_dir.join(path.file_name().unwrap());
                //fs::create_dir_all(next_dir_dest).unwrap();

                copy_dir(&path, &dest_dir.join(next_dir_dest))?;
            } else {
                let dest_file_path = &dest_dir.join(path.file_name().unwrap());
                fs::File::create(dest_file_path)?;
                fs::copy(&path, &dest_dir.with_file_name(dest_file_path)).unwrap();
            }
        }
    }
    Ok(())
}
