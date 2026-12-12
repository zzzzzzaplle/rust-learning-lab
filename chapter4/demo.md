# Paperdesk · 五分钟演示与验收

[课程](README.md) · [设计说明](design.md) · [可重复的命令行演练](paperdesk/examples/demo.rs)

## 演示前

先用演示样本跑一遍。以下命令从仓库根目录执行。每次演示选一个**新目录**，角色是单个本地用户。首次编译请在计时前完成。

```zsh
cargo run -p paperdesk --example sample -- .lab/show1/pdfs
cargo run -p paperdesk --example demo -- .lab/show1/pdfs
cargo run -p paperdesk --features desktop -- .lab/show1/a.sqlite
```

`demo` 会在临时目录演练，不写入 `a.sqlite`。第二次做完整演示，把路径中的 `show1` 换成 `show2` 即可。macOS 文件选择窗口可以按 `⌘⇧G`，输入终端运行 `pwd` 得到的仓库路径，再接上 `/.lab/show1/pdfs`。

## 现场脚本

| 时间 | 操作 | 观众应该看到的结果 |
| --- | --- | --- |
| 0:00～0:40 | 选择“导入目录”，选中 pdfs。再导入一次 | 第一次新增 2 篇，第二次重复 2 篇，列表总数不变 |
| 0:40～1:30 | 选“线程实验”，填作者、年份、标签“并发 Rust”，点“记为今天阅读”。新增第 8 页笔记，批注写“合并开销 会影响耗时”，保存 | 两个标签、页码和日期都在。保存后可切换文献 |
| 1:30～2:10 | 退出窗口，再用同一条桌面命令打开 a.sqlite。筛选“并发”，起止日期均填今天，搜索“开销” | 只命中“线程实验”。启用完整词后无结果，改成“合并开销”后命中 |
| 2:10～3:00 | 打开原文。关掉阅读器，用 Finder 将演示目录中的“线程实验.pdf”改名为“线程实验新版.pdf” | 返回程序，文件缺失提示出现。用“重新关联文件”选中改名后的 PDF，第 8 页批注保留 |
| 3:00～4:10 | 导出到新文件 `.lab/show1/library.json`，关闭窗口。按下方命令启动新库，点“恢复到空库”并选择该 JSON | 恢复 2 篇，打开线程实验，核对标签、页码和新路径。再次恢复时拒绝写入 |
| 4:10～5:00 | 展示一条故意制造重复编号的恢复测试和一张并发计时表 | 解释为什么一条失败时要回滚整次恢复，以及为什么多线程可能更慢 |

```zsh
cargo run -p paperdesk --features desktop -- .lab/show1/b.sqlite
cargo test -p paperdesk --test library backup_round_trip_and_rollback
cargo run --release -p note-index --example measure
```

只在演示样本上做改名实验。JSON 备份保留文件路径，不包含 PDF 二进制。演示窗口截图和导出备份可能包含本机路径，不要放进公开仓库。

## 自动化验收

```zsh
cargo test -p paperdesk --test library
cargo test -p paperdesk --features desktop --bin paperdesk
```

| 风险 | 对应测试或人工检查 |
| --- | --- |
| 一个损坏的文档中断整批导入 | `import_reports_duplicates_damage_and_progress` |
| 重启或重新关联丢掉笔记 | `saved_metadata_survives_restart_and_move` |
| 筛选组合错误、编辑后搜到旧词 | `combined_filters_and_fresh_index` |
| 无效日期、零页码污染已保存数据 | `invalid_page_and_bad_date_rejected` |
| 覆盖旧备份、恢复半本库 | `backup_round_trip_and_rollback` |
| 中文不显示、后台导入不通知窗口 | `render_and_import_without_opening_a_window` 覆盖无窗口绘制、消息、草稿状态和 macOS 中文字形 |
| 原生文件选择框、系统阅读器、窗口布局 | 按上方现场脚本手动验证 |

## 建议自评

| 分值 | 检查内容 |
| --- | --- |
| 30 | 核心流程可用，标签、日期、笔记组合筛选符合约定 |
| 20 | 数据库结构合理，去重与恢复失败均保留已有数据 |
| 15 | 后台导入期间仍可使用界面，能解释所有权与线程通信 |
| 15 | 自动化测试覆盖失败情况，有可重复的性能实验 |
| 10 | 设计文档说明需求边界、关系图和取舍 |
| 10 | 现场展示一条完整流程和一次异常恢复，能回答追问 |

**答辩练习**　保留用户填写的年份为空与使用数字 0 有什么区别？为什么文献路径和内部编号不能合二为一？如果数据量增长到十万篇，你会先测哪一步，再改哪一步？
