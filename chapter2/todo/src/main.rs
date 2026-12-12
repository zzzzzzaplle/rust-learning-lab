use std::{env, error::Error, path::PathBuf};
use todo::List;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::var_os("TODO_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| ".lab/tasks.json".into());
    let mut list = List::load(&path)?;
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("add") if args.len() == 2 => {
            let id = list.add(args[1].clone())?;
            list.save(&path)?;
            println!("已添加 #{id}");
        }
        Some("done") if args.len() == 2 => {
            let id = args[1].parse()?;
            list.finish(id).ok_or("找不到任务")?;
            list.save(&path)?;
            println!("已完成 #{id}");
        }
        Some("list") if args.len() == 1 || (args.len() == 2 && args[1] == "--open") => {
            for task in list.items() {
                if args.len() == 2 && task.done {
                    continue;
                }
                let mark = if task.done { "x" } else { " " };
                println!("[{mark}] #{} {}", task.id, task.title);
            }
        }
        _ => return Err("用法：todo add 标题 | done 编号 | list [--open]".into()),
    }
    Ok(())
}
