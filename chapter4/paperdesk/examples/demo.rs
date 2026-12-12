//! 走通入库、重启、检索、迁移与重新关联。只在临时目录中操作副本。
use anyhow::{Context, Result};
use paperdesk::{import_folder, Catalog, Filter, Library, Note};
use std::{env, fs, path::PathBuf};

fn main() -> Result<()> {
    let root = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| ".lab/samples".into());
    let temp = tempfile::tempdir()?;
    let db_file = temp.path().join("demo.sqlite");
    let mut db = Library::open(&db_file)?;
    let report = import_folder(&db, &root, |done, total| println!("导入 {done}/{total}"))?;
    println!(
        "新增 {}，重复 {}，警告 {}",
        report.added,
        report.duplicates,
        report.warnings.len()
    );
    let mut p = db
        .all()?
        .into_iter()
        .next()
        .context("请先运行 sample 创建样本")?;
    p.tags = vec!["并发".into()];
    p.notes.push(Note {
        page: 8,
        quote: String::new(),
        comment: "合并开销 会影响耗时".into(),
    });
    p.last_read = "2026-03-08".into();
    db.save(&p)?;
    drop(db);

    let db = Library::open(&db_file)?;
    let catalog = Catalog::new(db.all()?);
    let filter = Filter {
        query: "合并".into(),
        tag: "并发".into(),
        ..Default::default()
    };
    let hits = catalog.find(&filter)?;
    assert_eq!(hits.len(), 1);
    println!(
        "重启后命中 {} 第 {} 页",
        hits[0].title, hits[0].notes[0].page
    );

    let backup = temp.path().join("demo.json");
    db.export(&backup)?;
    let mut restored = Library::open(&temp.path().join("restored.sqlite"))?;
    restored.restore(&backup)?;
    assert_eq!(db.all()?, restored.all()?);
    let copy = temp.path().join("copy.pdf");
    fs::copy(&p.path, &copy)?;
    restored.relink(p.id, &copy)?;
    assert_eq!(restored.all()?[0].notes, p.notes);
    println!("备份一致，重新关联后批注仍在");
    Ok(())
}
