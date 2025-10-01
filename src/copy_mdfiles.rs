// copy_mdfiles.rs
//

use crate::utils::*;
use std::{
    fs,
    io::{self},
    path::{Path, PathBuf},
};

pub fn move_mdfiletree(source_base_dir: &Path, target_base_dir: &Path) -> io::Result<()> {
    move_mdfiletree_rec(
        source_base_dir,
        source_base_dir,
        target_base_dir,
        target_base_dir,
    )?;
    Ok(())
}

fn move_mdfiletree_rec(
    source_base_dir: &Path,
    source_cur_dir: &Path,
    target_base_dir: &Path,
    target_cur_dir: &Path,
) -> io::Result<()> {
    //TODO: change same current path with push and pop
    let mut root_dir_iter = std::fs::read_dir(source_cur_dir)?;
    let mut relevant_files_from_to: Vec<(PathBuf, PathBuf)> = Vec::new();
    loop {
        match root_dir_iter.next() {
            Some(res_dir) => {
                let next_dir = res_dir?;
                let next_dir_filetype = next_dir.file_type()?;
                let next_dir_path: PathBuf = next_dir.path();

                let mut new_copy_dir_path = target_cur_dir.to_path_buf();
                new_copy_dir_path.push(&next_dir_path.file_name().unwrap());

                if next_dir_filetype.is_dir() {
                    move_mdfiletree_rec(
                        &source_base_dir,
                        &next_dir_path,
                        &source_cur_dir,
                        &new_copy_dir_path,
                    )?;
                }
                // TODO: move file extensions into global static value or let them be dynamically
                // specifiable from the cli
                else if next_dir_filetype.is_file()
                    && contains_one_of_file_extensions(
                        &next_dir_path,
                        &["md", "png", "jpg", "jpeg", "gif"],
                    )
                {
                    relevant_files_from_to.push((next_dir_path, new_copy_dir_path));
                }
            }
            None => break,
        }
    }

    if !relevant_files_from_to.is_empty() {
        fs::create_dir_all(target_cur_dir)?;
        println!(
            "dir not empty, create new: {}",
            target_cur_dir.to_str().unwrap()
        );
    }

    for (from_path, to_path) in relevant_files_from_to.iter() {
        println!(
            "from: {}; to: {}",
            from_path.to_str().unwrap(),
            to_path.to_str().unwrap()
        );
        fs::copy(from_path, to_path)?;
    }

    Ok(())
}
