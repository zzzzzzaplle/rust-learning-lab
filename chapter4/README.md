# Chapter 4 · Paperdesk 个人文献库

[上一章](../chapter3/README.md) · [四章路线](../README.md) · [设计文档](design.md) · [演示与验收](demo.md)

**你现在要解决的问题**　读完一篇论文，记得第 8 页提到“合并开销”，却忘记了文件名。你希望从自己的笔记搜到原文，还能看到最近阅读时间。在移动 PDF 之后，所有笔记仍然应该保留。

本章约 8～11 周，以 Rust 核心、测试和设计说明作为主要成果。用一个桌面窗口承载筛选、列表、详情和笔记。每一节先写下你预计的结果，再做功能，最后只打开对应的参考文件。

## 先用三条命令体验成品

从仓库根目录运行，第一次编译桌面界面会下载较多依赖。只学核心时做到第二条就够了。

```zsh
cargo run -p paperdesk --example sample
cargo run -p paperdesk --example demo
cargo run -p paperdesk --features desktop
```

第一条在 `.lab/samples` 生成两份各 8 页的演示文档。只需要生成一次，已有目录时会拒绝覆盖。第二条用临时库演练保存、重启、查询、恢复和重新关联。第三条启动桌面版，默认数据文件是 `.lab/library.sqlite`。**演练和桌面版的数据相互独立**，第一次打开窗口看到空库是正常的。用“导入目录”选 `.lab/samples`，macOS 选择窗口中按 `⌘⇧.` 显示隐藏文件，也可按 `⌘⇧G` 输入完整路径。

命令末尾可加 `-- .lab/second.sqlite` 打开不同的数据库。建议始终从仓库根目录启动，避免相对路径指向不同位置。演示结束后关闭应用前，先点“保存修改”。

## 第 1 周 · 最短的持久化流程

新建独立练习，先只存标题。学过 JDBC 的话，可以把 `Connection` 理解成数据库连接。SQLite 在本机用一个文件保存数据，不需要单独启动数据库进程。

```zsh
cargo new exercises/my_desk --vcs none
cargo add rusqlite@0.33 --features bundled --manifest-path exercises/my_desk/Cargo.toml
```

把下面的代码写到练习工程的 `src/main.rs`。

```rust
use rusqlite::{params, Connection};

fn main() -> rusqlite::Result<()> {
    let db = Connection::open("exercises/my_desk/practice.sqlite")?;
    db.execute("CREATE TABLE IF NOT EXISTS papers (
        id INTEGER PRIMARY KEY, title TEXT NOT NULL UNIQUE
    )", [])?;
    let title = "线程实验";
    let added = db.execute(
        "INSERT INTO papers(title) VALUES (?1) ON CONFLICT(title) DO NOTHING",
        params![title],
    )?;
    let total: i64 = db.query_row("SELECT count(*) FROM papers", [], |row| row.get(0))?;
    println!("本次新增 {added}，共 {total} 篇");
    Ok(())
}
```

从仓库根目录把 `cargo run --manifest-path exercises/my_desk/Cargo.toml` 连续执行两次。全新库预期先显示“本次新增 1，共 1 篇”，然后是“本次新增 0，共 1 篇”。`?1` 是 SQL 中的参数位置，`params!` 负责传值，和 Rust 在语句末尾传播错误的 `?` 是两件事。

**先把错误做出来**　试想两篇同名论文。按标题唯一会误判，所以正式项目改按规范化的文件路径去重，内部使用稳定的整数编号。练习的简化表和正式库结构不同，使用两个独立文件。参考 [建表语句](paperdesk/src/schema.sql) 和 [rusqlite 用例](https://github.com/rusqlite/rusqlite#usage)。

## 第 2 周 · 从一条题录到标签与页码笔记

先在纸上写一份 `Paper`，给它两个标签和两条笔记。想一下把标题修改后，笔记应该跟随哪个字段。然后按 [数据模型](paperdesk/src/lib.rs) 把 `Paper` 和 `Note` 移到自己的 `src/lib.rs`。

1. 从 `id、title、path` 开始，每加一个字段写一个读取和保存测试。
2. 加入作者、年份和阅读状态。年份允许空白，也允许四位数字，阅读日期用 `YYYY-MM-DD`。练习一次非法日期。
3. 让 `Note` 包含页码、摘录和批注。先允许空列表，再要求有笔记时页码大于 0，摘录和批注至少填写一个。
4. 参考 [Library::save](paperdesk/src/database.rs)。把主表更新、替换标签、替换笔记包在同一笔事务里。只有全部成功才 `commit`。如果中途 `?` 返回，未提交的事务离开作用域并回滚。

```zsh
cargo test -p paperdesk --test library invalid_page_and_bad_date_rejected
```

**独立练习**　给同一篇论文加两条第 8 页笔记。删掉第一条，重启，剩下的仍应是第二条。为什么不能只用页码作为笔记的主键？

## 第 3 周 · 导入一个文件夹

先让单文件导入返回 `Result<Option<i64>>`。`Ok(Some(id))` 表示新增，`Ok(None)` 表示重复，`Err` 表示文件或数据库出了问题。把这三种结果分开，重复导入不会被算作失败。

在练习工程调用第三章的库。下面的路径参数从仓库根目录解析。Cargo 会把依赖记录在练习项目的清单中。

```zsh
cargo add --path chapter3/indexer --manifest-path exercises/my_desk/Cargo.toml
```

单独用 `note_index::scan(std::path::Path::new(".lab/samples"), &["pdf"])` 列出候选文件。再逐个规范化路径、检查扩展名和文件头，记录成功、重复及警告。导入期间不复制、不移动原 PDF。先读 [导入模块](paperdesk/src/import.rs)，找出进度是在哪里发出的。

```zsh
cargo test -p paperdesk --test library import_reports_duplicates_damage_and_progress
```

**独立练习**　混入一个内容为普通文字、扩展名为 `.pdf` 的样本。坏文件不能妨碍下一份有效论文入库。注意文件头检查只能作初筛，不能判断整份 PDF 是否完整。

## 第 4 周 · 复用索引并支持中文检索

先写 `find` 的测试，给出“并发”标签、同一天的起止日期和“开销”作为关键词。先只实现标题子串，再把作者、标签、摘录和批注加入检索范围。

- 普通模式用 `contains`，输入“开销”可以命中“合并开销”。大小写敏感。
- 完整词模式复用第三章的 `WordIndex<i64>`，索引键从路径换成文献编号。输入“开销”不会命中“合并开销”，输入完整词就可以。
- 标签筛选要求整项相等，日期包含两端。指定日期范围时，没有阅读日期的记录不会出现。
- 保存时从数据库重新构建 `Catalog`，这样编辑后的旧词不会留在索引里。数据量大时可将增量更新作为优化题。

```zsh
cargo test -p paperdesk --test library combined_filters_and_fresh_index
```

对照 [Catalog::find](paperdesk/src/lib.rs) 核对每条规则。练习加入作者前缀筛选，先准备两位同姓作者和一个不匹配的样本。

## 第 5 周 · 做一个能编辑的窗口

先打开 [egui 的入门示例](https://github.com/emilk/egui/blob/main/examples/hello_world/src/main.rs#L39-L52)，只找输入框和按钮。给自己的工程添加界面依赖，新建 `examples` 文件夹，把本周的最小窗口存到 `exercises/my_desk/examples/window.rs`。

```zsh
cargo add eframe@0.31.1 --no-default-features --features default_fonts,glow,x11,wayland --manifest-path exercises/my_desk/Cargo.toml
```

```rust
use eframe::egui;

#[derive(Default)]
struct Window { title: String, saved: String }

impl eframe::App for Window {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.text_edit_singleline(&mut self.title);
            if ui.button("Save").clicked() {
                self.saved = self.title.clone();
            }
            ui.label(&self.saved);
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native("My desk", Default::default(),
        Box::new(|_| Ok(Box::new(Window::default()))))
}
```

```zsh
cargo run --manifest-path exercises/my_desk/Cargo.toml --example window
```

输入 `Rust` 并点 Save，再把输入改为 `Threads`，下方仍显示 `Rust`。输入缓冲区和保存结果各有一份文字。这个窗口先练内存状态，下一步把按钮里的赋值替换成已测过的数据库保存。参考 [桌面入口](paperdesk/src/main.rs) 中的 `configure_fonts`、`sidebar` 和 `detail`。加载中文字体后再换中文标签。

**验收**　选中 A 后修改标题，在保存前点击 B。程序应明确提示先保存或撤销。不要每次绘制窗口时都写数据库，只有按钮事件触发时再提交。

## 第 6 周 · 窗口和导入线程如何交接

想想把读目录放进每次绘制窗口的函数会发生什么。现在把导入放到一个工作线程，主线程仍负责响应点击。对照 [Desk::start_import 和 receive](paperdesk/src/main.rs) 画一次消息的流向。

1. 主线程复制数据库路径，创建发送端 `tx` 与接收端 `rx`。
2. 工作线程按路径创建自己的连接，用 `Step(已处理, 总数)` 汇报进度，最后发 `Finished`。
3. 界面用 `try_recv` 尝试读取，空时让出本次绘制，稍后再检查。若发送端意外断开，清空忙碌状态并重新读库。
4. 检查导入过程中筛选仍能工作，结束后统计正确。两份样本可能瞬间完成，可在练习版里给每个文件增加短暂延迟观察，交付前删除延迟。

**独立练习**　实现“取消后续导入”。写明已提交的记录如何处理，证明再导入一次不会产生重复项。

## 第 7 周 · 迁移和故障恢复

把题录、标签和笔记导出到一个新的 JSON 文件。第一行数据要能让程序判断备份版本。恢复时先确认目标数据库是空库，在同一事务内逐项检查并写入。将第二条记录的编号故意改为与第一条相同，确认出现错误后第一条也没有写进去。

```zsh
cargo test -p paperdesk --test library backup_round_trip_and_rollback
cargo test -p paperdesk --test library saved_metadata_survives_restart_and_move
```

导出物包含绝对路径和个人笔记，请放在自己的本地目录里。PDF 需自行保管。文件移走后用“重新关联文件”更新路径，同一个文献编号下的标签和笔记继续保留。

## 第 8～11 周 · 独立验收与答辩

先读 [设计文档](design.md) 和 [验收用例](paperdesk/tests/library.rs)，再关掉参考实现独立补一个需求。建议从“只看有笔记的文献”起步。准备一篇有批注和一篇无批注的论文，在删除最后一条批注后重新筛选，交付失败测试、实现和通过记录。

按 [五分钟演示](demo.md) 从新数据库走一次完整流程。最后提交自己的设计图、关键测试、第三章测量数据和演示记录。可对照 [Wisp Study](https://github.com/xuzhougeng/WispStudy/blob/main/README.zh-CN.md) 的列表与笔记布局，解释保留哪些功能以及为什么。
