use anyhow::Result;
use paperdesk::{import_folder, Catalog, Filter, Library, Note, Paper};
use std::{fs, path::Path};

fn fixture(dir: &Path, name: &str) -> std::path::PathBuf {
    // 仅用于验证导入规则，界面演示使用 examples/sample.rs 生成的完整文档。
    let p = dir.join(name);
    fs::write(&p, b"%PDF-1.4\nfixture").unwrap();
    p
}

fn annotate(p: &mut Paper) {
    p.title = "线程与性能".into();
    p.author = "Lin".into();
    p.year = "2025".into();
    p.tags = vec!["并发".into()];
    p.last_read = "2026-03-08".into();
    p.status = "已读".into();
    p.notes = vec![Note {
        page: 8,
        quote: "Rust 线程".into(),
        comment: "合并开销".into(),
    }];
}

#[test]
fn import_reports_duplicates_damage_and_progress() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let db = Library::open(&dir.path().join("library.db"))?;
    let a = fixture(dir.path(), "a.pdf");
    db.add_pdf(&a)?;
    let nested = dir.path().join("nested");
    fs::create_dir(&nested)?;
    fixture(&nested, "b.PDF");
    fs::write(nested.join("broken.pdf"), b"not a PDF")?;
    let mut steps = vec![];
    let report = import_folder(&db, dir.path(), |done, total| steps.push((done, total)))?;
    assert_eq!(
        (report.added, report.duplicates, report.warnings.len()),
        (1, 1, 1)
    );
    assert_eq!(steps, [(0, 3), (1, 3), (2, 3), (3, 3)]);
    assert_eq!(db.all()?.len(), 2);
    Ok(())
}

#[test]
fn saved_metadata_survives_restart_and_move() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let db_path = dir.path().join("library.db");
    let old = fixture(dir.path(), "original.pdf");
    let mut db = Library::open(&db_path)?;
    db.add_pdf(&old)?;
    let mut p = db.all()?.remove(0);
    annotate(&mut p);
    db.save(&p)?;
    assert_eq!(db.add_pdf(&old)?, None);
    drop(db);
    let db = Library::open(&db_path)?;
    assert_eq!(db.all()?, [p.clone()]);
    let new = dir.path().join("moved.pdf");
    fs::rename(old, &new)?;
    assert!(!db.all()?[0].path.exists());
    db.relink(p.id, &new)?;
    p.path = new.canonicalize()?;
    assert_eq!(db.all()?, [p]);
    Ok(())
}

#[test]
fn combined_filters_and_fresh_index() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut db = Library::open(&dir.path().join("library.db"))?;
    db.add_pdf(&fixture(dir.path(), "a.pdf"))?;
    db.add_pdf(&fixture(dir.path(), "b.pdf"))?;
    let mut p = db.all()?.remove(0);
    annotate(&mut p);
    db.save(&p)?;
    let catalog = Catalog::new(db.all()?);
    let mut f = Filter {
        query: "开销".into(),
        tag: "并发".into(),
        since: "2026-03-08".into(),
        until: "2026-03-08".into(),
        ..Default::default()
    };
    assert_eq!(catalog.find(&f)?, [&p]);
    f.exact = true;
    assert!(catalog.find(&f)?.is_empty());
    f.query = "合并开销".into();
    assert_eq!(catalog.find(&f)?.len(), 1);
    f.tag = "其他".into();
    assert!(catalog.find(&f)?.is_empty());
    f.tag.clear();
    f.since = "2026-04-01".into();
    assert!(catalog.find(&f).is_err());
    f.until.clear();
    assert!(catalog.find(&f)?.is_empty());
    f.since.clear();
    p.notes[0].comment = "新结论".into();
    db.save(&p)?;
    let updated = Catalog::new(db.all()?);
    assert!(updated.find(&f)?.is_empty());
    f.query = "新结论".into();
    assert_eq!(updated.find(&f)?.len(), 1);
    p.notes.clear();
    p.tags.clear();
    db.save(&p)?;
    assert_eq!(db.all()?[0], p);
    Ok(())
}

#[test]
fn invalid_page_and_bad_date_rejected() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut db = Library::open(&dir.path().join("library.db"))?;
    db.add_pdf(&fixture(dir.path(), "a.pdf"))?;
    let before = db.all()?;
    let mut p = before[0].clone();
    annotate(&mut p);
    p.notes[0].page = 0;
    assert!(db.save(&p).is_err());
    p.notes[0].page = 1;
    p.last_read = "2026-02-30".into();
    assert!(db.save(&p).is_err());
    assert_eq!(db.all()?, before);
    Ok(())
}

#[test]
fn backup_round_trip_and_rollback() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut db = Library::open(&root.join("library.db"))?;
    db.add_pdf(&fixture(root, "a.pdf"))?;
    db.add_pdf(&fixture(root, "b.pdf"))?;
    let mut p = db.all()?.remove(0);
    annotate(&mut p);
    db.save(&p)?;
    let file = root.join("backup.json");
    db.export(&file)?;
    assert!(db.export(&file).is_err());
    let mut restored = Library::open(&root.join("other.db"))?;
    let mut invalid: serde_json::Value = serde_json::from_slice(&fs::read(&file)?)?;
    invalid["papers"][1]["id"] = invalid["papers"][0]["id"].clone();
    let corrupt = root.join("bad.json");
    fs::write(&corrupt, serde_json::to_vec(&invalid)?)?;
    assert!(restored.restore(&corrupt).is_err());
    assert!(restored.all()?.is_empty());
    assert_eq!(restored.restore(&file)?, 2);
    assert_eq!(db.all()?, restored.all()?);
    assert!(restored.restore(&file).is_err());
    assert_eq!(db.all()?, restored.all()?);
    Ok(())
}
