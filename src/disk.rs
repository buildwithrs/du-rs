use std::{
    fs::{self, Metadata},
    io,
    os::unix::fs::MetadataExt,
    path::PathBuf,
};

#[derive(Debug, Clone)]
pub struct FileSZ {
    pub name: PathBuf,
    pub level: u32,
    pub is_dir: bool,
    pub size: u64,
}

pub fn dir_size(path: &PathBuf) -> io::Result<(u64, Vec<FileSZ>)> {
    let meta = fs::symlink_metadata(path)?;
    let mut files = Vec::new();
    if !meta.is_dir() {
        files.push(FileSZ {
            name: path.clone(),
            level: 0,
            is_dir: false,
            size: disk_size(&meta),
        });

        return Ok((disk_size(&meta), files));
    }

    let total = dir_size_recur(path, 0, &mut files)?;
    Ok((total, files))
}

fn dir_size_recur(path: &PathBuf, level: u32, files: &mut Vec<FileSZ>) -> io::Result<u64> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        files.push(FileSZ {
            name: path.clone(),
            level,
            is_dir: false,
            size: disk_size(&meta),
        });

        return Ok(disk_size(&meta));
    }

    let mut total = 0; // total size

    for entry in fs::read_dir(path)? {
        let ent = entry?;
        let meta1 = fs::symlink_metadata(ent.path())?;
        if !meta1.is_dir() {
            let sz = disk_size(&meta1);
            total += sz;
            files.push(FileSZ {
                name: ent.path(),
                level,
                is_dir: false,
                size: sz,
            });
        } else {
            total += dir_size_recur(&ent.path(), level + 1, files)?;
        }
    }

    files.push(FileSZ {
        name: path.clone(),
        level,
        is_dir: true,
        size: total,
    });

    Ok(total)
}

fn disk_size(meta: &Metadata) -> u64 {
    meta.blocks() * 512
}
