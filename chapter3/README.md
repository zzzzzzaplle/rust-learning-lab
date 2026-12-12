# Chapter 3 · 从逐行搜索到多线程索引器

[上一章](../chapter2/README.md) · [四章路线](../README.md) · [下一章](../chapter4/README.md)

给同一批笔记查十个词，第二章的程序会把文件反复读十次。这里想花一次时间建立一张“词 → 出现位置”的表，后面十次都查表。做完再回答一个问题，更多线程是否一定值得？

## 开课实验 · 先说明搜索规则

```zsh
cargo run -p line-search -- 并发 resources/notes/rust.txt
cargo run -p note-index --example serial
cargo run -p note-index -- resources/notes 2 Rust 并发 并发编程
```

第一个程序找子串。第三个程序按空白分割、区分大小写、保留标点。同一行同一个词重复两次只留一个位置。

| 查询 | 预计命中 | 为什么 |
| --- | --- | --- |
| Rust | rust.txt 第 1 行、week2/reading.md 第 2 行 | 第二个文件的两个 Rust 同行，合并为一条 |
| 并发 | rust.txt 第 1 行、week2/reading.md 第 3 行 | “并发编程”是一个完整词 |
| 并发编程 | rust.txt 第 3 行 | 仅这个词完整相同 |
| rust | 0 条 | 区分大小写 |

先画出查 `Rust` 时的两条结果。之后每次重构，都用这份 [样本](../resources/notes) 验证。

## 第 1 周 · 认识文件系统

```zsh
cargo new exercises/my_index --vcs none
```

把下面的版本放进 `exercises/my_index/src/main.rs`。本章自己的工程都在根目录运行 `cargo run --manifest-path exercises/my_index/Cargo.toml`。

```rust
use std::{fs, io};

fn main() -> io::Result<()> {
    for entry in fs::read_dir("resources/notes")? {
        let entry = entry?;
        let path = entry.path();
        println!("{} 目录={}", path.display(), entry.file_type()?.is_dir());
    }
    Ok(())
}
```

第一次 `?` 处理打开目录失败，第二次处理读取具体条目失败。`read_dir` 只列一层，所以你看得到 `week2`，没有直接看到里面的笔记。`PathBuf` 自己保存路径，`&Path` 让函数借用路径。它们的关系和 `String`、`&str` 很相似。

**独立实现**　用 `Vec<PathBuf>` 当作栈，先把根目录放进去。每次 `pop` 一项，遇到目录就把子项 `push` 回去，遇到普通文件就看扩展名。先让它找到两个文件，再加忽略软链接、记录失败路径和排序。只读练习目录。参考 [scan](indexer/src/lib.rs) 和 [walkdir 的循环](https://github.com/BurntSushi/walkdir#example)。

## 第 2 周 · 从一段文字推导出索引

先不想线程。把下面这段独立程序放进自己的 `src/main.rs`，上一轮的目录遍历可以移到 `src/lib.rs` 的 `pub fn scan` 里。

```rust
use std::collections::{HashMap, BTreeSet};

fn main() {
    let text = "Rust Rust 线程\nRust 并发";
    let mut table: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for (line, body) in text.lines().enumerate() {
        for word in body.split_whitespace() {
            table.entry(word.to_owned()).or_default().insert(line + 1);
        }
    }
    println!("{:?}", table.get("Rust"));
}
```

预测 `Some({1, 2})`。`entry` 找到一个词的槽位，`or_default` 在第一次看到它时放入空集合。`BTreeSet` 自动去重和排序。`word` 只是当前文件中的借用，原始文字在处理下一个文件前就可能释放，所以把词复制成拥有所有权的 `String`。如果只保存切片，思考一下它们要向谁借到什么时候。

**你的改动**　将集合元素从 `usize` 改为 `(PathBuf, usize)`，插入时写 `(path.clone(), line + 1)`。输入改为上周得到的路径。试着把 `read_to_string` 失败的路径塞进 `Vec<String>` 继续处理其他文件。参考 [单线程入口](indexer/examples/serial.rs)，在库里依次查找 `scan`、`serial`、`WordIndex::add`、`query`。

**进阶阅读**　参考实现的 `WordIndex<K>` 把位置中的文件标识抽成泛型。`K: Ord + Clone` 要求它可以排序和复制。第三章使用路径，第四章改用数据库的文献编号。查不到词时 `get` 返回 `None`，`into_iter().flatten()` 让它表现为空迭代器。先看懂具体的路径版，再读泛型版。

## 第 3 周 · 先分工，再谈共享

现在只练习把任务分给两个线程。暂时用四个数字代替四份文件。把这段保存为自己工程的 `examples/two.rs`，先新建 `examples` 目录。

```rust
fn main() {
    let files = vec![3, 5, 7, 11];
    let (left, right) = files.split_at(2);
    let total = std::thread::scope(|scope| {
        let a = scope.spawn(move || left.iter().sum::<i32>());
        let b = scope.spawn(move || right.iter().sum::<i32>());
        a.join().unwrap() + b.join().unwrap()
    });
    println!("合计 {total}，原列表仍有 {} 项", files.len());
}
```

```zsh
cargo run --manifest-path exercises/my_index/Cargo.toml --example two
```

输出应为 `合计 26，原列表仍有 4 项`。`move` 捕获的是两个切片引用，原始向量仍属于主线程。`scope` 保证工作线程不会活过这一作用域，所以可以借用局部数据。`join` 等待一个线程并取回结果。示例在固定输入下用 `unwrap` 简写，工程版把异常转成错误。

把 `a.join()` 移到创建 `b` 之前试想一次。结果依然是 26，但第二个任务只能等第一个结束才能开始。[官方示例](https://github.com/rust-lang/book/blob/main/listings/ch16-fearless-concurrency/listing-16-02/src/main.rs) 也值得只看 `join` 在哪里。[标准库 scope 说明](https://doc.rust-lang.org/std/thread/fn.scope.html) 可以帮助你核对借用范围。

### 把数字换回文件

1. 对已排序的路径调用 `split_at(paths.len() / 2)`。两个线程分别调用之前写好的 `serial`。
2. 每个线程只写自己的索引，返回后才合并。先写 `for (word, positions) in other.words`，再想怎样保留原表已有的位置。提示，`extend` 可以把第二个集合逐项加入第一个。
3. 先启动所有线程，再统一等待。合并警告后排序，让比较结果不受哪个线程先完成的影响。
4. 将 2 推广到 `n`。第 `i` 批的左端点是 `i * len / n`，右端点是 `(i + 1) * len / n`，区间左闭右开。拿 7 个文件、3 个线程画出来，应分为 `[0,2) [2,4) [4,7)`。

先尝试实现，再看 [build 和 merge](indexer/src/lib.rs)。线程数限制在 1～32，有效工作线程不超过文件数。空目录和单文件走简单路径。多个线程无须共同修改一张表，所以此处没有引入全局锁。

## 第 4 周 · 测试和性能实验

```zsh
cargo test -p note-index
cargo run --release -p note-index --example measure
```

打开 [实验代码](indexer/examples/measure.rs)。它临时生成 120 个文件，每个文件 100 行，同一行里 `Rust` 出现两次。每次都应查到 12,000 个位置。计时只覆盖读文件、分词、建表与合并，目录扫描、构造样本、比较结果和打印都排除在外。单线程先生成基准答案，每一轮对比**整张索引和警告**，随后将五个耗时从小到大排序，取中间一个。`--release` 打开优化，首轮编译时间没有算进去。

在本次 Apple Silicon Mac 的一次运行中得到下表。数字单位是微秒，机器负载、系统缓存和运行顺序都会影响结果。请另外填自己的表。

| 工作线程 | 连续五次 | 中位数 |
| --- | --- | --- |
| 1 | 137671、293292、105714、103243、117033 | 117033 |
| 2 | 133036、127783、139145、132191、132227 | 132227 |
| 4 | 108357、103431、104779、91800、91550 | 103431 |

这次两线程更慢，四线程略快。一个可检验的解释是额外的分配和合并成本抵消了部分并行收益。要区分磁盘与计算影响，可以先把所有字符串读进内存，再只计分词、建表和合并时间。不要仅根据一次测量判断哪个线程数最好。

## 第 5～6 周可选挑战

- **异常路径**　把一个无效 UTF-8 文件放入临时样本。只允许它自己被跳过。对照 `parallel_matches_serial_including_errors`，再覆盖不存在的目录和零个工作线程。
- **性能**　统计同一词在同一行重复出现时发生了几次路径克隆。把路径换成整数编号，另存一张编号到路径的表，比较改造前后的结果。
- **设计**　看 [GlintIndex 的工程拆分](https://github.com/riccione/glintindex#architecture)，用三句话说明哪些函数应该放在库里、哪些只负责显示、第四章能直接复用什么。

**结课验收**　请交付一个可重复查询的 CLI、一组单线程与多线程对照测试、一张自己测量的表和一个对结果的解释。参考版在同一次命令中查多个词，进程结束后释放内存索引。下一章会把文献保存在数据库里，再从记录重建索引。

[开始文献库项目](../chapter4/README.md)
