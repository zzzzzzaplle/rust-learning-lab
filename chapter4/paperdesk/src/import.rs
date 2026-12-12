use crate::Library;
use anyhow::{ensure, Result};
use std::path::Path;

#[derive(Default, Debug)]
pub struct Progress {
    pub total: usize,
    pub processed: usize,
    pub added: usize,
    pub duplicates: usize,
    pub warnings: Vec<String>,
}

pub fn import_folder(
    db: &Library,
    root: &Path,
    mut progress: impl FnMut(usize, usize),
) -> Result<Progress> {
    ensure!(root.is_dir(), "请选择目录");
    let files = note_index::scan(root, &["pdf"]);
    let mut result = Progress {
        total: files.paths.len(),
        warnings: files.warnings,
        ..Default::default()
    };
    progress(0, result.total);
    for path in files.paths {
        match db.add_pdf(&path) {
            Ok(Some(_)) => result.added += 1,
            Ok(None) => result.duplicates += 1,
            Err(e) => result.warnings.push(format!("{} | {e}", path.display())),
        }
        result.processed += 1;
        progress(result.processed, result.total);
    }
    Ok(result)
}
