# 第一章学习进度

- 当前：第二课 · 函数与返回值。已讨论页码选用 `u32`（32 位无符号整数）的原因，以及编译器如何根据 `next_page(page)` 推断 `page` 的类型。
- 已完成：配置 Rust、运行 Hello World、理解 `cargo check` 和 `cargo run`，用变量打印当前页和计算出的下一页。
- 已自测：起始页改为 `20` 后输出 `20` 和 `21`，已复现 `E0384` 并用 `mut` 修复。
- 第二课：已编写 `next_page`，复现 `E0308` 并删掉末尾分号。已讨论 `current + 1` 和 `return current + 1;` 都能返回页码，单写 `current + 1;` 会让函数体得到 `()`。
- 下一步：在 `main` 中恢复 `let page = 20;`，删掉额外的 `page = page + 1;`。运行 `cargo run` 确认输出 20 和 21，再给 `next_page(20)` 写第一个单元测试。
