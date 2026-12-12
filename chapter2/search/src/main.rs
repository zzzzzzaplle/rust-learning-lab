use std::{env, fs, process::ExitCode};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 || args[0].is_empty() {
        return Err("用法：line-search 关键词 文件路径".into());
    }
    let body = fs::read_to_string(&args[1]).map_err(|e| format!("读取 {} 失败，{e}", args[1]))?;
    let hits = line_search::search(&args[0], &body);
    if hits.is_empty() {
        println!("没有匹配行");
    }
    for (number, line) in hits {
        println!("{number} | {line}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
