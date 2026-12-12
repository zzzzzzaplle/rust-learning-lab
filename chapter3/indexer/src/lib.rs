//! 文件发现、分词、并行建表相互独立。桌面程序也可以给数据库中的笔记建表。
use std::{
    collections::{BTreeSet, HashMap},
    fs, io,
    path::{Path, PathBuf},
    thread,
};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub paths: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

/// 只跟随普通目录。软链接可能形成环，也可能把扫描带到练习目录之外。
pub fn scan(root: &Path, extensions: &[&str]) -> Scan {
    let mut result = Scan::default();
    let mut stack = vec![root.to_owned()];
    while let Some(path) = stack.pop() {
        let info = match fs::symlink_metadata(&path) {
            Ok(info) => info,
            Err(e) => {
                result.warnings.push(format!("{} | {e}", path.display()));
                continue;
            }
        };
        if info.is_dir() {
            match fs::read_dir(&path) {
                Ok(entries) => {
                    for item in entries {
                        match item {
                            Ok(entry) => stack.push(entry.path()),
                            Err(e) => result.warnings.push(format!("{} | {e}", path.display())),
                        }
                    }
                }
                Err(e) => result.warnings.push(format!("{} | {e}", path.display())),
            }
        } else if info.is_file()
            && path
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|ext| extensions.iter().any(|x| ext.eq_ignore_ascii_case(x)))
        {
            result.paths.push(path);
        }
    }
    result.paths.sort();
    result.warnings.sort();
    result
}

#[derive(Debug, PartialEq, Eq)]
pub struct WordIndex<K: Ord> {
    words: HashMap<String, BTreeSet<(K, usize)>>,
}

impl<K: Ord> Default for WordIndex<K> {
    fn default() -> Self {
        Self {
            words: HashMap::new(),
        }
    }
}

impl<K: Ord + Clone> WordIndex<K> {
    pub fn add(&mut self, key: K, text: &str) {
        for (line_no, line) in text.lines().enumerate() {
            for word in line.split_whitespace() {
                self.words
                    .entry(word.to_owned())
                    .or_default()
                    .insert((key.clone(), line_no + 1));
            }
        }
    }

    pub fn query(&self, word: &str) -> impl Iterator<Item = &(K, usize)> {
        self.words.get(word).into_iter().flatten()
    }

    fn merge(&mut self, other: Self) {
        for (word, positions) in other.words {
            self.words.entry(word).or_default().extend(positions);
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub index: WordIndex<PathBuf>,
    pub warnings: Vec<String>,
}

pub fn serial(paths: &[PathBuf]) -> Report {
    let mut report = Report::default();
    for path in paths {
        match fs::read_to_string(path) {
            Ok(body) => report.index.add(path.clone(), &body),
            Err(e) => report.warnings.push(format!("{} | {e}", path.display())),
        }
    }
    report.warnings.sort();
    report
}

pub fn build(paths: &[PathBuf], workers: usize) -> io::Result<Report> {
    if !(1..=32).contains(&workers) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "线程数必须为 1 到 32",
        ));
    }
    if workers == 1 || paths.len() < 2 {
        return Ok(serial(paths));
    }
    let count = workers.min(paths.len());
    thread::scope(|scope| {
        let mut jobs = Vec::new();
        for i in 0..count {
            let part = &paths[i * paths.len() / count..(i + 1) * paths.len() / count];
            jobs.push(scope.spawn(move || serial(part)));
        }
        let mut all = Report::default();
        for job in jobs {
            let report = job
                .join()
                .map_err(|_| io::Error::other("工作线程提前退出"))?;
            all.index.merge(report.index);
            all.warnings.extend(report.warnings);
        }
        all.warnings.sort();
        Ok(all)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedup_same_line_but_keep_distinct_lines() {
        let mut table = WordIndex::default();
        table.add(9, "Rust Rust 并发编程\nRust 并发");
        assert_eq!(
            table.query("Rust").copied().collect::<Vec<_>>(),
            [(9, 1), (9, 2)]
        );
        assert_eq!(table.query("并发").copied().collect::<Vec<_>>(), [(9, 2)]);
    }

    #[test]
    fn empty_and_bad_worker_counts() {
        let dir = tempfile::tempdir().unwrap();
        let files = scan(dir.path(), &["txt"]);
        assert!(files.paths.is_empty());
        assert_eq!(build(&[], 4).unwrap(), Report::default());
        assert!(build(&[], 0).is_err());
        assert!(build(&[], 33).is_err());
        assert_eq!(scan(&dir.path().join("absent"), &["md"]).warnings.len(), 1);
    }

    #[test]
    fn parallel_matches_serial_including_errors() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("sub")).unwrap();
        for i in 0..7 {
            fs::write(root.join(format!("sub/{i}.MD")), format!("Rust {i}\nRust")).unwrap();
        }
        fs::write(root.join("bad.txt"), [0xff]).unwrap();
        fs::write(root.join("ignore.csv"), "Rust").unwrap();
        let files = scan(root, &["txt", "md"]);
        assert_eq!(files.paths.len(), 8);
        let expected = serial(&files.paths);
        assert_eq!(expected.warnings.len(), 1);
        assert_eq!(expected.index.query("Rust").count(), 14);
        for n in [1, 2, 3, 4, 32] {
            assert_eq!(expected, build(&files.paths, n).unwrap());
        }
    }
}
