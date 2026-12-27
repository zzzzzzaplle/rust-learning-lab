# 项目索引

## 独立实战项目

每个项目使用独立目录，入口和开发约定放在项目根目录，需求和架构放在项目自己的 `docs/` 下。

- [PhotoVault](photovault/README.md) · 苹果相册批量整理。先看[需求](photovault/docs/requirements.md)和[跨设备备份方案](photovault/docs/architecture.md)，Rust 开发已暂停。

## 课程参考实现

实现和讲义放在同一章，避免不同副本不同步。手写练习放在 [exercises](../exercises/README.md)。

| 项目 | 最先读哪一段 | 再看哪里 |
| --- | --- | --- |
| [阅读进度](../chapter1/reading/src/main.rs) | `let page` | 两个占位符 |
| [猜数字](../chapter2/guess/src/main.rs) | `number` | `play` 的输入替身 |
| [文本搜索](../chapter2/search/src/lib.rs) | `search` | [文件错误处理](../chapter2/search/src/main.rs) |
| [待办清单](../chapter2/todo/src/lib.rs) | `finish` | 载入和替换文件 |
| [多线程索引](../chapter3/indexer/src/lib.rs) | `serial` | `build` 和 [性能测量](../chapter3/indexer/examples/measure.rs) |
| [个人文献库](../chapter4/README.md) | [演练入口](../chapter4/paperdesk/examples/demo.rs) | [数据库](../chapter4/paperdesk/src/database.rs) 和 [界面](../chapter4/paperdesk/src/main.rs) |
