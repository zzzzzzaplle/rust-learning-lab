从仓库根目录进入 `projects/photovault`。

按照以下顺序完整阅读项目文档：
1. AGENTS.md
2. README.md
3. docs/requirements.md
4. docs/architecture.md

严格遵守 AGENTS.md 中的协作规范。

阅读完成后，请简要说明：
1. 你对项目目标的理解。
2. 当前项目的开发进度。
3. 技术架构是否存在问题或潜在风险。
4. 你建议的下一步工作。

继续先讨论，架构确认前不写功能代码。每轮结束前同步已确认的需求并更新本交接文件，包括仅讨论的回合。接续同一轮工作时无需重复首次概览。

## 当前交接

- 两端沿用 `codex/photovault-docs` 分支。先核对提交。当前方案见[架构文档](photovault/docs/architecture.md)，验收条件见[需求文档](photovault/docs/requirements.md)。
- Mac 已核实 osxphotos 0.78.3，已有只读盘点结果。个人交接文档和统计快照在 Mac 的 `projects/photovault/private/osxphotos/`，不随 Git 同步。工具与脚本留在原安装目录。
- 下一步经授权在 Windows 用虚构文件对比直连和日常代理设置下的 OneDrive 上传与恢复。尚未部署自动备份，也未完成真实媒体备份。当前没有获准删除的批次。视频按批复核，分类沿用苹果内置分类。
- 暂停 Rust 开发和云端 AI 分析。已精简需求与架构文档，旧版可从 Git 历史查阅。
