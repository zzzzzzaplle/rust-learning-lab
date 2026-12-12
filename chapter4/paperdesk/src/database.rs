use crate::{pdf_path, Note, Paper};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::Duration};
use tempfile::NamedTempFile;

pub struct Library(Connection);

#[derive(Serialize, Deserialize)]
struct Backup {
    version: u32,
    papers: Vec<Paper>,
}

impl Library {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.execute_batch(include_str!("schema.sql"))?;
        Ok(Self(db))
    }

    // None 表示已入库。避免 REPLACE 删除旧记录及其批注。
    pub fn add_pdf(&self, path: &Path) -> Result<Option<i64>> {
        let path = pdf_path(path)?;
        let title = path.file_stem().context("缺少文件名")?.to_string_lossy();
        let count = self.0.execute(
            "INSERT INTO papers(path,title,author,year,status,last_read)
             VALUES (?1,?2,'','','未读','') ON CONFLICT(path) DO NOTHING",
            params![path.to_str(), title.trim()],
        )?;
        Ok((count == 1).then(|| self.0.last_insert_rowid()))
    }

    pub fn all(&self) -> Result<Vec<Paper>> {
        let mut base = self
            .0
            .prepare("SELECT id,path,title,author,year,status,last_read FROM papers ORDER BY id")?;
        let mut tags = self
            .0
            .prepare("SELECT name FROM tags WHERE paper_id=?1 ORDER BY name")?;
        let mut notes = self
            .0
            .prepare("SELECT page,quote,comment FROM notes WHERE paper_id=?1 ORDER BY position")?;
        let mut rows = base.query([])?;
        let mut papers = Vec::new();
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let paper = Paper {
                id,
                path: row.get::<_, String>(1)?.into(),
                title: row.get(2)?,
                author: row.get(3)?,
                year: row.get(4)?,
                status: row.get(5)?,
                last_read: row.get(6)?,
                tags: tags
                    .query_map([id], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?,
                notes: notes
                    .query_map([id], |r| {
                        Ok(Note {
                            page: r.get(0)?,
                            quote: r.get(1)?,
                            comment: r.get(2)?,
                        })
                    })?
                    .collect::<rusqlite::Result<_>>()?,
            };
            papers.push(paper);
        }
        Ok(papers)
    }

    pub fn save(&mut self, paper: &Paper) -> Result<()> {
        paper.validate()?;
        let tx = self.0.transaction()?;
        let count = tx.execute(
            "UPDATE papers SET title=?1,author=?2,year=?3,status=?4,last_read=?5 WHERE id=?6",
            params![
                paper.title,
                paper.author,
                paper.year,
                paper.status,
                paper.last_read,
                paper.id
            ],
        )?;
        ensure!(count == 1, "文献不存在");
        save_children(&tx, paper)?;
        tx.commit()?;
        Ok(())
    }

    pub fn relink(&self, id: i64, path: &Path) -> Result<()> {
        let path = pdf_path(path)?;
        let n = self.0.execute(
            "UPDATE papers SET path=?1 WHERE id=?2",
            params![path.to_str(), id],
        )?;
        ensure!(n == 1, "文献不存在");
        Ok(())
    }

    pub fn export(&self, path: &Path) -> Result<()> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let backup = Backup {
            version: 1,
            papers: self.all()?,
        };
        let mut temp = NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(temp.as_file_mut(), &backup)?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path)
            .context("导出失败，请使用一个新文件名")?;
        Ok(())
    }

    pub fn restore(&mut self, path: &Path) -> Result<usize> {
        let data: Backup = serde_json::from_reader(fs::File::open(path)?)?;
        ensure!(data.version == 1, "不支持此备份版本");
        let tx = self
            .0
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0))?;
        ensure!(count == 0, "只能恢复到空库。请换一个新数据库");
        for p in &data.papers {
            p.validate()?;
            tx.execute("INSERT INTO papers(id,path,title,author,year,status,last_read) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![p.id,p.path.to_str(),p.title,p.author,p.year,p.status,p.last_read])?;
            save_children(&tx, p)?;
        }
        tx.commit()?;
        Ok(data.papers.len())
    }
}

fn save_children(tx: &Transaction<'_>, p: &Paper) -> Result<()> {
    tx.execute("DELETE FROM tags WHERE paper_id=?1", [p.id])?;
    tx.execute("DELETE FROM notes WHERE paper_id=?1", [p.id])?;
    for tag in &p.tags {
        tx.execute(
            "INSERT INTO tags(paper_id,name) VALUES (?1,?2) ON CONFLICT DO NOTHING",
            params![p.id, tag],
        )?;
    }
    for (i, note) in p.notes.iter().enumerate() {
        tx.execute(
            "INSERT INTO notes(paper_id,position,page,quote,comment) VALUES (?1,?2,?3,?4,?5)",
            params![p.id, i as i64, note.page, note.quote, note.comment],
        )?;
    }
    Ok(())
}
