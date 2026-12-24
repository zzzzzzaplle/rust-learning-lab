# Rust 项目课 · 从第一行代码到个人文献库

**从 [第一课 · 在 Mac 上运行你的第一段 Rust](chapter1/第一课.md) 开始。** 每章有中文讲义、实践任务和可运行的参考实现。先动手，再打开对应的源码。已有 Rust 环境的读者可以直接从下表选课。

**给你一堆论文和读书笔记，怎样找出上周读过、标了“并发”、第 8 页有笔记的那一篇？** 第二章先在一段文字里找词，第三章把搜索范围扩展到文件夹，第四章把论文、标签和页码笔记关联起来。

## 学习节奏

每周 4～6 小时，建议分三次。第一次跟着写一个能跑的小功能，第二次合上示范换个输入重写，第三次加一个需求、测一个错误情况并复盘。按动手结果调整周数，预计 18～24 周。

| 章节 | 参考用时 | 成果 | 我会怎样教 |
| --- | --- | --- | --- |
| [1 · Hello, Rust](chapter1/README.md) | 1 周 | 从零创建并运行一个程序 | 我示范一步，你改一步 |
| [2 · 三个小项目](chapter2/README.md) | 5～6 周 | 猜数字、文本搜索器、待办清单 | 先带写，能自己改小功能后，再读完整小例子 |
| [3 · 多线程文件索引器](chapter3/README.md) | 4～6 周 | 可复用的索引库、命令行工具和性能对比表 | 我给可跑的单线程版示例，带你拆解，你实现增量需求 |
| [4 · 本地个人文献库](chapter4/README.md) | 8～11 周 | 桌面应用、设计文档、自动化测试和演示 | 先一起打通一条流程，再由你按需求和测试独立实现模块，我做代码讲评 |

**什么时候减少提示？** 你能不照抄就改一个小功能、解释改动并举出一个失败的输入，就可以开始拆完整例子。能自己把需求写成测试并定位失败原因后，再进入独立实现。遇到陌生语法，随时回到逐行示范。

每次先从自己的空工程写起。下面的 GitHub 链接都是课后对照材料，每次只找一个函数或一段循环。大型仓库只看指定功能，无需从头读源码或跑通整个项目。

## 独立实战项目

[PhotoVault · 苹果相册批量整理](projects/photovault/README.md) 从视频备份计划开始练习 Rust。当前提供[需求](projects/photovault/docs/requirements.md)和[架构设计](projects/photovault/docs/architecture.md)，尚无可运行程序。其他课程示例见[项目索引](projects/README.md)。

## 如何使用这个仓库

已有本地副本时，直接用 VS Code 打开包含本文件和 `Cargo.toml` 的目录。换电脑时再克隆。

```zsh
git clone https://github.com/zzzzzzaplle/rust-learning-lab.git
cd rust-learning-lab
```

后续命令默认在仓库根目录运行。使用稳定版 Rust。首次运行会下载依赖，桌面版单独启用。下面每行都可以单独执行。

```zsh
cargo run -p reading
cargo run -p guess -- 42
cargo run -p line-search -- 并发 resources/notes/rust.txt
cargo run -p todo -- list
cargo run -p note-index -- resources/notes 2 Rust 并发
cargo run -p paperdesk --features desktop
```

命令中的 `-p` 选择项目，`--` 后面的参数由你的程序读取。练习写在 [exercises](exercises/README.md)，每章独立的参考实现放在对应的 `chapterN/` 目录。可以用 [复盘表](notes/README.md) 记录问题。示例运行数据默认写在当前目录的 `.lab/`，已从 Git 忽略。请勿把自己的论文、导出文件或笔记上传到公开仓库。

想核对整套实现，可运行 `cargo test --workspace --all-features --all-targets --locked`。还可在 macOS 上运行 [一键检查脚本](scripts/check.sh)（`bash scripts/check.sh`），用临时数据依次演练六个项目。第四章另有[设计说明](chapter4/design.md)和[五分钟演示](chapter4/demo.md)。

## Chapter 1 · Hello, Rust

先认识 Rust 适用的场景，再把 `rustup`、`rustc`、`cargo` 和 VS Code 各自的工作分清。用 Java 的 `main` 和 C 的 `printf` 理解入口和输出，顺手练习读编译错误。

- **动手**　[打开第一课](chapter1/第一课.md)，从安装检查做到打印一条阅读记录。
- **过关**　关掉终端再打开，能自己进入工程、修改源码并重新运行。知道只想检查代码时用哪条命令。
- **对照**　[Rust 官方教材里的 Cargo 工程](https://github.com/rust-lang/book/blob/main/src/ch01-03-hello-cargo.md)。找到 `src/main.rs`，核对自己的入口文件。

## Chapter 2 · 三个从零开始的小项目

### 2.1 猜数字 · 先让程序听懂输入

第一版把答案固定成 `42`。先原样打印输入，再判断大小，然后加循环，最后才换随机数。每次只增加一个行为。

- **用到才学**　输入文字为什么要用 `String`，为什么要 `mut`，怎样用 `trim` 去掉回车，用 `match` 区分转换成功和失败。
- **验收**　依次输入 `abc`、`20`、`60`、`42`。程序先提醒输入数字，再提示小了、大了，最后猜中退出。自己加一个“有效猜测次数”计数器，非法输入不计数。
- **只看一处**　[官方猜数字的第一版](https://github.com/rust-lang/book/blob/main/listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs) 中的 `read_line(&mut guess)`。试着说出谁要改写这段文字。

### 2.2 文本搜索器 · 在一篇笔记里找词

先搜索程序里写好的三行文字，再读取一个 UTF-8 文本文件，最后允许从命令行传入关键词和路径。

- **用到才学**　先用函数返回命中行数，再取出命中的行。拿 Java 的 `String` 作参照，分清持有文字的 `String` 和暂时借来读的 `&str`。用 `Result` 处理文件读取失败。
- **验收**　在三行笔记中让第 1、3 行含有“并发”。程序应打印这两行，搜不到时给出空结果，文件不存在时给出带路径的提示。自己加行号。
- **只看一处**　[官方 minigrep 的搜索循环](https://github.com/rust-lang/book/blob/main/listings/ch12-an-io-project/listing-12-19/src/lib.rs#L6-L10)。先看 `lines`、`contains` 和 `push`，函数签名中的生命周期符号留到需要返回借用时再讲。

### 2.3 待办清单 · 保存一组有状态的记录

先用 `Task` 表示一条任务，只放编号、标题、完成状态。再让 `Vec<Task>` 管理多条任务，依次做新增、列出、按编号完成，最后保存到本地 JSON 文件。

- **用到才学**　`struct` 放数据，`impl` 写方法。对照 Java 的 `this`，用“查看清单”和“添加任务”区分 `&self` 与 `&mut self`，用编号找不到的情况理解 `Option`。
- **验收**　添加两条任务，只完成第二条。重启后第一条仍未完成，第二条已完成。不存在的编号不会误改其他任务。自己加一个“只看未完成”选项。
- **只看两处**　[社区待办清单的 add 和 list](https://github.com/Rushclin/todo-cli/blob/master/src/todo.rs#L26-L58)。只比较这两个方法的第一个参数，日期和优先级先跳过。

> **你提到的 self-contain**　如果你见过的是 Python 的 `def add(self, task)`，这里的 `self` 指调用这个方法的实例，类似 Java 的 `this`。如果你看到的是英文 *self-contained example*，意思是示例自成一体，所需上下文已经给齐。学 Rust 不需要先补 Python。做到清单时，我们再用同一组任务对照 [Python 的实例方法](https://docs.python.org/zh-cn/3/tutorial/classes.html#method-objects) 和 [Rust 的方法](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)。

## Chapter 3 · 多线程文件索引器

**目标**　给程序一个练习文件夹，输入关键词就能找到对应文件和行号。最初只处理 UTF-8 的 `.txt` 和 `.md`。索引可以先理解成书末的关键词表，查词时直接拿到位置，无需每次重读所有文件。

| 里程碑 | 这一步只增加什么 | 可以亲自验证的结果 |
| --- | --- | --- |
| 1. 列文件 | 先读一层，再递归读子目录，认识路径类型 | 在小样本里找出两份笔记，跳过图片，列出读取失败的路径 |
| 2. 单线程建索引 | 复用第二章的逐行读取，按空白分词，用 `HashMap` 保存“词 → 文件与行号” | 输入 `Rust`，能找到两份笔记里的命中行。重复查询不重扫文件 |
| 3. 两个线程分工 | 路径分两批，每个线程各建一张表，主线程等待并合并 | 能画出数据交给谁、谁负责合并。排序去重后，结果与单线程逐项一致 |
| 4. 做成可复用的库 | 把扫描、建表、查询从终端交互中分出来，补上测试和计时 | 命令行和测试能调用同一个查询函数。空目录、同一行重复出现、无效文本都有测试 |

第一版按空白分词，搜索 `并发` 时能查到“Rust 并发 笔记”，不会自动切分“并发编程”。第四章对中文标题和笔记另做子串匹配，课上用这两个例子讲清搜索规则的差别。

**性能实验**　固定同一批文件和相同的分词规则，用发布模式分别测 1、2、4 个工作线程。先核对输出，再各跑 5 次，记录建索引耗时的中位数。小样本下多线程可能更慢，能说明测量范围和可能原因就达标。

**分次对照**　先看 [walkdir 的第一个循环](https://github.com/BurntSushi/walkdir#example)，再看 [Rust 官方线程示例](https://github.com/rust-lang/book/blob/main/listings/ch16-fearless-concurrency/listing-16-02/src/main.rs) 的 `spawn` 和 `join`。做完后看 [GlintIndex 的目录结构](https://github.com/riccione/glintindex#architecture)，找出它如何让命令行和桌面界面共用搜索代码。

## Chapter 4 · 毕设规模的本地个人文献库

**演示场景**　导入一个论文目录，给一篇论文加“并发”标签，在第 8 页记下为什么多线程可能更慢。关闭应用再打开，按阅读时间和标签找到它，搜到那条笔记，再用系统阅读器打开原文。

初步选用 egui 做界面，SQLite 文件保存本地数据。主窗口只保留筛选栏、文献列表和详情区。工程量放到下面六个可分别测试的模块中。每个模块都先做最小可用的一步。

| 模块 | 起步功能 | 做到什么程度算完成 |
| --- | --- | --- |
| 文献与存储 | 保存一篇论文的标题和路径 | 支持作者、年份、阅读状态、最近阅读时间。关闭重开后可恢复，数据库能从空库初始化 |
| 批量导入 | 手动选择一个 PDF | 扫描目录、按规范化路径去重、显示进度，汇总成功、重复和失败的文件 |
| 检索 | 按标题找子串 | 复用第三章的扫描和索引代码，支持笔记检索、标签与时间段组合筛选。编辑后能搜到新内容 |
| 标注 | 给论文添加一条页码笔记 | 支持标签、页码、摘录、批注的增删改查，拒绝无效页码。原 PDF 保持原样 |
| 桌面交互 | 列表选中后显示详情 | 中文标题显示正常。后台导入时界面仍可操作，能打开原文。文件移动后提示重新关联，已有笔记保留 |
| 数据迁移 | 导出一条记录 | 导出整库元数据和笔记，再导入空库，核对文献、标签、笔记关系。原 PDF 单独存放 |

先做“手动录入一篇 → 保存 → 重启后找回”这条最短流程，再逐步增加批量处理和后台任务。PDF 先交给系统阅读器显示，标注保存在本地数据库里。内嵌阅读器、扫描件文字识别和云同步可留作选修。

**结课交付物**

- [ ] 能在 Mac 本地运行的程序、启动说明，以及可以公开演示的小样本。
- [ ] 设计文档，含需求边界、模块关系图、数据表关系图、后台索引流程和异常恢复策略。
- [ ] 自动化测试与结果记录，覆盖去重、筛选、笔记更新、重启恢复、原文丢失、导出再导入。附第三章的性能对比表。
- [ ] 一段约 5 分钟的演示，跑通上面的场景，再现场处理一次原文件被移动的情况。

**分次对照**　看 [Wisp Study 中文说明](https://github.com/xuzhougeng/WispStudy/blob/main/README.zh-CN.md) 里的列表、标签和笔记如何配合。写界面时只看 [egui 的输入框和按钮](https://github.com/emilk/egui/blob/main/examples/hello_world/src/main.rs#L39-L52)。写数据库时只看 [rusqlite 的建表、插入与查询示例](https://github.com/rusqlite/rusqlite#usage)。示例使用内存数据库，文献库要用文件数据库才能在重启后保留记录。

---

接下来打开 [Chapter 1 · 第一课](chapter1/第一课.md)。每节完成后保留你的源码、命令和输出，再根据实际掌握情况决定是否进入下一节。
