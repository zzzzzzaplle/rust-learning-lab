# 2.2 · 文本搜索器

[上一个项目](../guess/README.md) · [第二章](../README.md) · [下一个项目](../todo/README.md)

**先看要解决的事。** 打开 [三行样本](../../resources/notes/rust.txt)。同时包含“并发”两个字的是第 1 行和第 3 行。我们要知道它们原来的位置，不能把第二个命中写成第 2 行。

## 第一次 · 先写一个只算数的函数

```zsh
cargo new exercises/my_search --vcs none
```

在 `exercises/my_search/src/main.rs` 里输入下列版本。

```rust
fn count(query: &str, text: &str) -> usize {
    let mut total = 0;
    for line in text.lines() {
        if line.contains(query) {
            total += 1;
        }
    }
    total
}

fn main() {
    let text = String::from("并发入门\n借用\n并发实验");
    let hits = count("并发", &text);
    println!("命中 {hits} 行");
    println!("原文仍可用 {text}");
}
```

```zsh
cargo run --manifest-path exercises/my_search/Cargo.toml
```

`String` 拥有可增长的文字缓冲区，`&str` 是借用的一段 UTF-8 文本。函数只需要读内容，所以传 `&text` 即可。变量 `text` 仍由 `main` 拥有。`usize` 通常用来表示长度和下标。

**做一次所有权实验。** 在 `main` 中给 `let hits` 前加上 `let moved = text;`，改为 `count("并发", &moved)`，让最后一行仍打印 `text`。你会遇到 E0382。Java 中两个引用可以继续指向同一个对象。这里 `String` 的拥有者换成了 `moved`，旧名字不能继续用。若只是想多读一次，试试 `let view = &text;`，把 `view` 传给 `count`。最后去掉实验代码。

## 第二次 · 返回原文的行

在自己的 `src/lib.rs` 新建这个函数，先用单元测试驱动它。

```rust
pub fn search<'a>(query: &str, body: &'a str) -> Vec<(usize, &'a str)> {
    let mut hits = Vec::new();
    if query.is_empty() {
        return hits;
    }
    for (i, line) in body.lines().enumerate() {
        if line.contains(query) {
            hits.push((i + 1, line));
        }
    }
    hits
}

#[test]
fn original_numbers() {
    let body = "并发并发\n借用\n并发编程";
    assert_eq!(search("并发", body), vec![(1, "并发并发"), (3, "并发编程")]);
}
```

```zsh
cargo test --manifest-path exercises/my_search/Cargo.toml --lib
```

从右向左读返回类型。`(usize, &str)` 是一对行号和文字，`Vec` 把这些对放在可增长的列表中。`enumerate()` 从 0 数起。先给所有行编号，再筛选，才不会改变位置。`pub` 让二进制入口能调用库里的代码。

**为什么写 `'a`？** 两个参数都是借来的，返回的行却只来自 `body`。同一个标记把原文和返回值的有效范围联系起来。它不会延长原文的寿命。若一个函数内部读文件、然后想直接返回指向那份本地文字的切片，函数结束后原文就要释放。可以让调用者持有原文，或者返回拥有文字的 `String`。对照 [minigrep](https://github.com/rust-lang/book/blob/main/listings/ch12-an-io-project/listing-12-19/src/lib.rs#L3-L13)，找出我们多保存了哪个值。

## 第三次 · 读文件和参数

用下面的版本替换自己的 `src/main.rs`。项目名是 `my_search`，所以入口使用 `my_search::search`。

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let query = args.next().ok_or("缺少关键词")?;
    let path = args.next().ok_or("缺少文件路径")?;
    let body = std::fs::read_to_string(&path)
        .map_err(|e| format!("读取 {path} 失败，{e}"))?;
    let hits = my_search::search(&query, &body);
    if hits.is_empty() {
        println!("没有匹配行");
    }
    for (n, line) in hits {
        println!("{n} | {line}");
    }
    Ok(())
}
```

`skip(1)` 跳过程序名。`next` 可能没有下一个值，`ok_or` 给“没有”补上一个错误原因。`map_err` 只处理失败情况，`|e|` 是一个匿名函数的参数。`Box<dyn ...>` 让这个入口可以向外返回多种错误。以后写公共库时可以再细分错误类型。

```zsh
cargo run --manifest-path exercises/my_search/Cargo.toml -- 并发 resources/notes/rust.txt
cargo run -p line-search -- 并发 resources/notes/rust.txt
cargo run -p line-search -- 借用 resources/notes/rust.txt
cargo run -p line-search -- Rust resources/notes/missing.txt
```

前两条都应显示下列结果。第三条没有匹配，第四条故意使用错误路径，应失败且指出文件名。看 [入口](src/main.rs) 怎样给终端返回非零退出状态，再看 [库](src/lib.rs) 的空查询规则。

```text
1 | Rust 并发 笔记
3 | 并发编程 需要 实验
```

**独立题**　实现一个只忽略 ASCII 大小写的选项。输入 `rust` 时希望匹配 `Rust`，输出仍要保留原大小写。提示，做判断时可使用 `to_ascii_lowercase()`，压入 `Vec` 时仍然压入原文。另测空文件、空关键词、同一行两次命中和 Windows 换行。
