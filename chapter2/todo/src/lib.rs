use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};
use tempfile::NamedTempFile;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct List {
    tasks: Vec<Task>,
}

impl List {
    pub fn add(&mut self, title: String) -> Result<u64, &'static str> {
        if title.trim().is_empty() {
            return Err("标题不能为空");
        }
        let last = self.tasks.iter().map(|task| task.id).max().unwrap_or(0);
        let id = last.checked_add(1).ok_or("编号用尽")?;
        self.tasks.push(Task {
            id,
            title,
            done: false,
        });
        Ok(id)
    }

    pub fn items(&self) -> &[Task] {
        &self.tasks
    }

    pub fn finish(&mut self, id: u64) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = true;
        Some(task)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(tmp.as_file_mut(), self)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_changes_nothing() {
        let mut list = List::default();
        assert!(list.add(" ".into()).is_err());
        assert_eq!(list.add("读论文".into()), Ok(1));
        assert!(list.finish(99).is_none());
        assert!(!list.items()[0].done);
    }
    #[test]
    fn restart_preserves_tasks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        let mut list = List::load(&path).unwrap();
        list.add("借用".into()).unwrap();
        list.add("并发".into()).unwrap();
        list.finish(2).unwrap();
        list.save(&path).unwrap();
        let loaded = List::load(&path).unwrap();
        assert_eq!(loaded.items(), list.items());
        assert!(!loaded.items()[0].done && loaded.items()[1].done);
    }
    #[test]
    fn malformed_json_is_not_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.json");
        fs::write(&path, "{").unwrap();
        assert!(List::load(&path).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "{");
    }
}
