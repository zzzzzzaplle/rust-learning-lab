use note_index::{build, scan};
use std::{env, error::Error, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let root = args
        .next()
        .ok_or("用法：note-index 目录 线程数 关键词...")?;
    let workers = args.next().ok_or("缺少线程数")?.parse()?;
    let words: Vec<_> = args.collect();
    if words.is_empty() {
        return Err("请至少给一个关键词".into());
    }
    let files = scan(Path::new(&root), &["txt", "md"]);
    let report = build(&files.paths, workers)?;
    for warning in files.warnings.iter().chain(&report.warnings) {
        eprintln!("跳过 {warning}");
    }
    for word in words {
        println!("查询 {word}");
        let mut n = 0;
        for (file, line) in report.index.query(&word) {
            println!("{}:{line}", file.display());
            n += 1;
        }
        println!("共 {n} 处");
    }
    Ok(())
}
