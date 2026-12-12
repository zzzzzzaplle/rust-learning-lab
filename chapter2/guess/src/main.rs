use std::cmp::Ordering;
use std::io::{self, BufRead, Write};

// 同一套规则既处理玩家的输入，也检查演示模式的固定答案。
fn number(text: &str) -> Option<u8> {
    match text.trim().parse::<u8>() {
        Ok(n @ 1..=100) => Some(n),
        _ => None,
    }
}

fn play(input: impl BufRead, mut out: impl Write, secret: u8) -> io::Result<()> {
    let mut tries = 0;
    writeln!(out, "猜一个 1 到 100 的整数，输入 q 退出。")?;
    for line in input.lines() {
        let line = line?;
        if line.trim() == "q" {
            break;
        }
        let guess = match number(&line) {
            Some(n) => n,
            None => {
                writeln!(out, "请输入 1 到 100 的整数")?;
                continue;
            }
        };
        tries += 1;
        match guess.cmp(&secret) {
            Ordering::Less => writeln!(out, "小了")?,
            Ordering::Greater => writeln!(out, "大了")?,
            Ordering::Equal => {
                writeln!(out, "猜中了！有效猜测 {tries} 次")?;
                return Ok(());
            }
        }
    }
    writeln!(out, "结束，有效猜测 {tries} 次")
}

fn main() -> io::Result<()> {
    let secret = match std::env::args().nth(1) {
        Some(s) => number(&s).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "固定答案必须在 1 到 100 之间")
        })?,
        None => rand::random_range(1..=100),
    };
    play(io::stdin().lock(), io::stdout().lock(), secret)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        assert_eq!(number(" 1 "), Some(1));
        assert_eq!(number("100"), Some(100));
        for s in ["", "-2", "0", "101", "256", "abc"] {
            assert_eq!(number(s), None);
        }
    }
    #[test]
    fn invalid_turns_are_free() {
        let mut out = Vec::new();
        play(&b"abc\n20\n60\n42\n50\n"[..], &mut out, 42).unwrap();
        assert!(String::from_utf8(out)
            .unwrap()
            .ends_with("小了\n大了\n猜中了！有效猜测 3 次\n"));
    }
    #[test]
    fn quits_without_more_input() {
        for input in ["q\n42\n", ""] {
            let mut out = Vec::new();
            play(input.as_bytes(), &mut out, 42).unwrap();
            assert!(String::from_utf8(out).unwrap().contains("有效猜测 0 次"));
        }
    }
}
