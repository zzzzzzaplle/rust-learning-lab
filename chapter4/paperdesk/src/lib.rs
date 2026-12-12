mod database;
mod import;
pub use database::Library;
pub use import::{import_folder, Progress};

use anyhow::{ensure, Result};
use chrono::NaiveDate;
use note_index::WordIndex;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub const STATES: [&str; 3] = ["未读", "在读", "已读"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub page: u32,
    pub quote: String,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paper {
    pub id: i64,
    pub path: PathBuf,
    pub title: String,
    pub author: String,
    pub year: String,
    pub status: String,
    pub last_read: String,
    pub tags: Vec<String>,
    pub notes: Vec<Note>,
}

fn date_ok(text: &str) -> bool {
    text.is_empty()
        || (text.len() == 10
            && NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok_and(|day| day.to_string() == text))
}

fn pdf_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
}

// 只检查文件类型和文件头。实际阅读交给系统阅读器。
pub fn pdf_path(path: &Path) -> Result<PathBuf> {
    let path = fs::canonicalize(path)?;
    ensure!(path.is_file() && pdf_extension(&path), "请选择 PDF 文件");
    ensure!(path.to_str().is_some(), "文件路径需要是 UTF-8");
    let mut magic = [0; 5];
    fs::File::open(&path)?.read_exact(&mut magic)?;
    ensure!(&magic == b"%PDF-", "缺少 PDF 文件头");
    Ok(path)
}

impl Paper {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.id > 0 && self.path.is_absolute() && pdf_extension(&self.path),
            "无效的编号或 PDF 路径"
        );
        ensure!(!self.title.trim().is_empty(), "标题不能为空");
        ensure!(
            self.year.is_empty()
                || (self.year.len() == 4 && self.year.bytes().all(|c| c.is_ascii_digit())),
            "年份请填四位数字，或留空"
        );
        ensure!(STATES.contains(&self.status.as_str()), "阅读状态无效");
        ensure!(date_ok(&self.last_read), "阅读日期应为 YYYY-MM-DD，或留空");
        for tag in &self.tags {
            ensure!(
                !tag.is_empty() && !tag.contains(char::is_whitespace),
                "单个标签不能含空格"
            );
        }
        for note in &self.notes {
            ensure!(note.page > 0, "页码从 1 开始");
            ensure!(
                !note.quote.trim().is_empty() || !note.comment.trim().is_empty(),
                "请填写摘录或批注"
            );
        }
        Ok(())
    }

    fn searchable(&self) -> String {
        let mut text = format!("{}\n{}\n{}", self.title, self.author, self.tags.join(" "));
        for note in &self.notes {
            text.push_str(&format!("\n{}\n{}", note.quote, note.comment));
        }
        text
    }
}

#[derive(Default)]
pub struct Filter {
    pub query: String,
    pub tag: String,
    pub since: String,
    pub until: String,
    pub status: String,
    pub exact: bool,
}

#[derive(Default)]
pub struct Catalog {
    pub papers: Vec<Paper>,
    index: WordIndex<i64>,
}

impl Catalog {
    pub fn new(papers: Vec<Paper>) -> Self {
        let mut index = WordIndex::default();
        for p in &papers {
            index.add(p.id, &p.searchable());
        }
        Self { papers, index }
    }

    pub fn find(&self, f: &Filter) -> Result<Vec<&Paper>> {
        ensure!(
            date_ok(&f.since) && date_ok(&f.until),
            "日期请填写 YYYY-MM-DD"
        );
        ensure!(
            f.until.is_empty() || f.since <= f.until,
            "起始日期不能晚于截止日期"
        );
        let term = f.query.trim();
        let ids: BTreeSet<i64> = self.index.query(term).map(|(id, _)| *id).collect();
        let mut result = Vec::new();
        for p in &self.papers {
            if !f.tag.trim().is_empty() && !p.tags.iter().any(|tag| tag == f.tag.trim()) {
                continue;
            }
            if !f.status.is_empty() && p.status != f.status {
                continue;
            }
            if !f.since.is_empty() && p.last_read < f.since {
                continue;
            }
            if !f.until.is_empty() && (p.last_read.is_empty() || p.last_read > f.until) {
                continue;
            }
            let matches = if f.exact {
                ids.contains(&p.id)
            } else {
                p.searchable().contains(term)
            };
            if term.is_empty() || matches {
                result.push(p);
            }
        }
        Ok(result)
    }
}
