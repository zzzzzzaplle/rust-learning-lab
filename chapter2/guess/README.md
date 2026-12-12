# 2.1 · 猜数字

[第二章目录](../README.md) · [下一个项目](../search/README.md)

**目标**　输入 `abc → 20 → 60 → 42`，程序依次提醒格式、偏小、偏大、猜中。猜中时统计 3 次。先别用随机数，这样可以重复验证同一条路径。

## 第一次练习 · 程序收到的真是数字吗

```zsh
cargo new exercises/my_guess --vcs none
```

在 `exercises/my_guess/src/main.rs` 写入第一版。

```rust
use std::io;

fn main() -> io::Result<()> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    println!("原始输入 {line:?}");
    println!("去掉两端空白后是 {}", line.trim());
    Ok(())
}
```

```zsh
cargo run --manifest-path exercises/my_guess/Cargo.toml
```

输入带空格的 ` 42 ` 并回车。第一行里的 `\n` 是换行符。`:?` 使用调试格式，能让通常看不见的字符显现。第二行只剩 `42`，此时它仍是文字。

- `use` 类似 Java 的 `import`。`String::new()` 创建一个可拥有、可增长的字符串。
- `&mut line` 把写入这个字符串的权限临时借给 `read_line`。它会追加内容，所以循环里要重新创建或清空它。
- `io::Result<()>` 表示读写可能失败。`?` 遇错时把错误交给调用者。`Ok(())` 表示成功结束，没有要返回的业务值。

**你来做**　把 `mut` 删掉试一次，观察错误指向哪一行，再恢复。参考 [echo.rs](examples/echo.rs)，也可用 `cargo run -p guess --example echo` 单独运行。

## 第二次练习 · 一次判断

在 `main` 外面写一个只负责转换的函数。

```rust
fn number(text: &str) -> Option<u8> {
    match text.trim().parse::<u8>() {
        Ok(n) if (1..=100).contains(&n) => Some(n),
        _ => None,
    }
}
```

`u8` 可表示 0 到 255，其范围比游戏规则宽，所以解析成功后仍要检查边界。`Option` 只有“有一个值”和“没有值”两种情况。`match` 像带穷尽检查的分支判断，`_` 接住其余情况。这里不需要区分拼写错误和超范围，统一返回 `None`。

把原来两条 `println!` 换成下面的分支，再运行四次。先预测 `0`、`42`、`100`、`abc` 各走哪一条。

```rust
match number(&line) {
    Some(n) if n < 42 => println!("小了"),
    Some(n) if n > 42 => println!("大了"),
    Some(_) => println!("猜中了"),
    None => println!("请输入 1 到 100 的整数"),
}
```

## 第三次练习 · 持续输入

用以下内容替换 `main`，保留 `use std::io;` 和 `number`。先看每个跳转改变了什么。

```rust
fn main() -> io::Result<()> {
    let secret = 42;
    let mut tries = 0;
    loop {
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 || line.trim() == "q" {
            break;
        }
        let guess = match number(&line) {
            Some(n) => n,
            None => {
                println!("请输入 1 到 100 的整数");
                continue;
            }
        };
        tries += 1;
        if guess == secret {
            println!("猜中了！有效猜测 {tries} 次");
            break;
        }
        println!("{}", if guess < secret { "小了" } else { "大了" });
    }
    Ok(())
}
```

`continue` 跳过本轮剩下的代码，`break` 退出整个循环。`read_line` 返回零字节意味着输入已经结束。把计数器放进 `loop` 会怎样？把 `tries += 1` 移到 `match` 前面会怎样？每次只改一个地方。

```zsh
printf 'abc\n20\n60\n42\n' | cargo run --manifest-path exercises/my_guess/Cargo.toml
```

## 第四次练习 · 再换随机数

```zsh
cargo add rand@0.9 --manifest-path exercises/my_guess/Cargo.toml
```

把 `let secret = 42;` 改成 `let secret: u8 = rand::random_range(1..=100);`。注意这一行仍然在循环外，`..=` 包含右端的 100。

**课后对照**　先看 [官方读取输入示例](https://github.com/rust-lang/book/blob/main/listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs)，再看 [完整实现](src/main.rs)。参考版把输入输出作为 `play` 的参数，`impl BufRead` 表示接受任何能按行读取的类型。这样测试可以用一段字节代替键盘，用 `Vec<u8>` 收集打印结果。`Ok(n @ 1..=100)` 同时检查范围和绑定数字，与上面的带条件分支效果相同。

```zsh
printf 'abc\n20\n60\n42\n' | cargo run -p guess -- 42
cargo test -p guess
cargo run -p guess
```

**独立题**　增加最多 5 次有效猜测的限制。写两组输入证明“第 5 次猜中”成功、“第 5 次仍没猜中”结束。先处理猜中的分支，再决定是否达到上限。
