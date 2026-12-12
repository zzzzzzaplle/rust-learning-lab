use note_index::{build, scan, serial};
use std::{error::Error, fs, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    // 所有线程数使用完全相同的输入。临时文件在退出时自动清理。
    let dir = tempfile::tempdir()?;
    for n in 0..120 {
        fs::write(
            dir.path().join(format!("paper-{n}.txt")),
            format!("Rust 并发 文件 {n} Rust\n").repeat(100),
        )?;
    }
    let files = scan(dir.path(), &["txt"]);
    assert_eq!(files.paths.len(), 120);
    let expected = serial(&files.paths);
    assert!(expected.warnings.is_empty());
    assert_eq!(expected.index.query("Rust").count(), 12000);
    println!("线程数 | 5 次建表耗时（微秒） | 中位数（微秒）");
    for workers in [1, 2, 4] {
        let mut times = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            let report = build(&files.paths, workers)?;
            times.push(start.elapsed().as_micros());
            assert_eq!(report, expected);
        }
        let mut sorted = times.clone();
        sorted.sort_unstable();
        println!("{workers} | {times:?} | {}", sorted[2]);
    }
    Ok(())
}
