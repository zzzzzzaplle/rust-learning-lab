use note_index::{scan, serial};
use std::path::Path;

fn main() {
    let files = scan(Path::new("resources/notes"), &["md", "txt"]);
    for path in &files.paths {
        println!("找到 {}", path.display());
    }
    let report = serial(&files.paths);
    for (file, line) in report.index.query("Rust") {
        println!("命中 {} 第 {line} 行", file.display());
    }
}
