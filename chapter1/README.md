# Chapter 1 · 从第一行输出到第一个测试

[四章路线](../README.md) · [第一课](第一课.md) · [下一章](../chapter2/README.md)

## 第一课 · 先让程序跑起来

用 35～50 分钟完成 [环境配置、Hello World 和阅读进度](第一课.md)。第一次只做这三件事。

1. 在终端确认 `rustc --version` 和 `cargo --version` 能返回版本号。
2. 从空项目运行 `Hello, world!`，亲手修改一次打印内容。
3. 复现并修复 `E0384`，再独立完成两行输出。

关掉终端重新打开。若能找到自己的 `main.rs` 并再次运行程序，就进入第二课。

## 第二课 · 为什么把一行加法写成函数

假如终端和未来的桌面应用都要算下一页，如果两处各写一次，需求变化时很容易漏改。把计算单独放进函数，既能复用，也可以不启动界面就验证它。

先到你自己的 `exercises/hello_rust/src/main.rs`。保留第一课的程序，在 `main` **外面**增加下面的函数。

```rust
fn next_page(current: u32) -> u32 {
    current + 1
}
```

对照 Java 的 `int nextPage(int current) { return current + 1; }` 来读。Rust 把形参类型放在名字后面，箭头后面写返回类型。`u32` 是无符号的 32 位整数。我们先假定页码在普通书籍范围内。

函数体最后一行没有分号，这个表达式的值就是返回值。故意给它加一个分号，运行 `cargo check`，观察提示中的 `expected u32` 和 `()`。分号让这行成为语句，函数就没有返回所需的数字。删掉分号再试。

把原来计算下一页的那一行改成 `let tomorrow = next_page(page);`，第二条打印语句里的占位符也换成 `{tomorrow}`。把当前页改成 20，预期明天从 21 页开始。变量名字与函数名字分开，读起来更清楚。

### 让电脑代替你反复核对

在同一文件末尾再加一个独立的函数。

```rust
#[test]
fn after_twenty() {
    assert_eq!(next_page(20), 21);
}
```

在自己的 `hello_rust` 目录执行 `cargo test`。标着 `#[test]` 的函数由测试程序调用。`assert_eq!` 会比较两边是否相等。把期望值 21 暂时改成 22，读一次失败消息中的左右两边，再改回来。

**你来改需求**　书只有 20 页，正在读最后一页时应停在第 20 页。写一个新函数 `advance(page: u32, total: u32) -> u32`，让 `advance(8, 20)` 返回 9，`advance(20, 20)` 返回 20。约定传入的页码都合法。先写两个测试，再做实现。

<details>
<summary>提示与参考写法</summary>

```rust
fn advance(page: u32, total: u32) -> u32 {
    if page < total { page + 1 } else { total }
}
```

这里的 `if` 也能产生一个值。两个分支都返回 `u32`，所以整个表达式可以直接放在函数末尾。先判断再加一，也避开了最大页码上直接加一可能造成的溢出。

</details>

**本章验收**　能说清 `cargo check`、`cargo run` 和 `cargo test` 分别会不会运行 `main` 或测试函数。能够解释为什么一次运行中的变量要修改时才需要 `mut`。

[继续第二章](../chapter2/README.md)
