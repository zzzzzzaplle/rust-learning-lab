请进入项目目录：
/Users/macbookair/Desktop/CodeBase/rust-learning-lab/projects/photovault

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

- Mac 和 Windows 共用 `codex/photovault-docs` 分支下的 [PhotoVault](photovault/README.md)。从各自的仓库根目录进入 `projects/photovault`，先核对分支和提交，再看[跨设备备份提议](photovault/docs/architecture.md#跨设备备份提议)。
- Git 仅共享项目文档、代码、忽略规则和虚构示例。Mac 的 `projects/photovault/private/osxphotos/` 存放个人交接文档和统计快照，已排除在 Git 之外。工具与脚本仍在原安装目录，重新运行会在那里生成新报告。
- 当前暂停 Rust 练习，先用现成工具解决视频备份和图片清理。优先使用苹果内置分类，需要时再加文件夹和相册。沿用用户复核后按批确认删除的约定，禁止自动删除。
- Windows 使用 Clash，每月代理额度不超过 100 GB。建议 Mac 分批导出，Windows 独立留存，先测 OneDrive，Google Drive 备用。用户预计 OneDrive 可直连，尚未验证。下一步经授权用虚构文件分别测试退出 Clash 和日常配置下的上传与恢复。确认实际备份程序的流量路径后再确定云端方案。未部署。
- 未来恢复 Rust 练习时再讨论 Video 和 BackupPlan。未创建 Cargo 工程。视频双版本和再次剪辑的判断仍需验证，详见架构文档。
