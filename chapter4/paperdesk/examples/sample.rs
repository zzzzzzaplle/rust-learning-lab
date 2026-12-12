//! 在一个新目录中生成两份可用系统阅读器打开的 8 页演示文档。不需要外部服务。
use anyhow::{ensure, Result};
use std::{env, fmt::Write, fs, path::PathBuf};

fn document(title: &str) -> String {
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Count 8 /Kids [4 0 R 6 0 R 8 0 R 10 0 R 12 0 R 14 0 R 16 0 R 18 0 R] >>"
            .into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
    ];
    for page in 1..=8 {
        let text=format!("BT /F1 22 Tf 60 730 Td ({title} / Page {page}) Tj 0 -48 Td /F1 13 Tf (Paperdesk - sample for annotation practice) Tj ET\n");
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",3+2*page));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{text}endstream",
            text.len()
        ));
    }
    let mut pdf = "%PDF-1.4\n".to_string();
    let mut offsets = vec![];
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj\n{obj}\nendobj", i + 1).unwrap();
    }
    let xref = pdf.len();
    let count = objects.len() + 1;
    writeln!(pdf, "xref\n0 {count}\n0000000000 65535 f ").unwrap();
    for n in offsets {
        writeln!(pdf, "{n:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Root 1 0 R /Size {count} >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    pdf
}

fn main() -> Result<()> {
    let dir = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| ".lab/samples".into());
    ensure!(!dir.exists(), "请指定一个尚不存在的目录，已有文件不会覆盖");
    fs::create_dir_all(dir.join("week2"))?;
    fs::write(dir.join("线程实验.pdf"), document("Threads and Tasks"))?;
    fs::write(dir.join("week2/搜索笔记.pdf"), document("Search Notes"))?;
    println!("演示目录 {}", dir.canonicalize()?.display());
    Ok(())
}
