use std::io;

fn main() -> io::Result<()> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    println!("原始输入 {line:?}");
    println!("去掉两端空白后是 {}", line.trim());
    Ok(())
}
