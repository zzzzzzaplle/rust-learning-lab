# 自己写代码的地方

在仓库根目录运行以下命令。第一章已经创建过 `hello_rust` 时不用重复。

```zsh
cargo new exercises/hello_rust --vcs none
cargo run --manifest-path exercises/hello_rust/Cargo.toml
```

每个练习各有自己的 `Cargo.toml`。根目录的工作区已排除下表的六个练习路径，因此即使练习暂时编译不过，你仍能运行全部参考实现。请沿用下表中的目录名。各练习子目录默认仅保存在本地。想备份时请单独保存，避免误传个人数据。

| 练习名 | 从哪里开始 | 第一个能验证的结果 |
| --- | --- | --- |
| hello_rust | [第一课](../chapter1/第一课.md) | 输出下一页 |
| my_guess | [猜数字](../chapter2/guess/README.md) | 能复述输入 |
| my_search | [文本搜索](../chapter2/search/README.md) | 只打印命中的原始行 |
| my_todo | [待办清单](../chapter2/todo/README.md) | 只改变指定编号 |
| my_index | [文件索引](../chapter3/README.md) | 单线程和多线程结果一致 |
| my_desk | [文献库](../chapter4/README.md) | 重启后仍能找到记录 |

每周选一次，在不打开答案的情况下重做一个小步骤。遇到错误，先记录最短输入、第一条错误和你认为该改的行。然后对照源码，说明你的做法和参考做法有什么不同。
