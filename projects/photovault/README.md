# PhotoVault

先分批备份 iCloud 照片图库里的独立视频，再批量审查截图和重复照片。分类优先沿用苹果“照片”的内置分类。

**当前进度**　Mac 已完成只读盘点。下一步在 Windows 用虚构文件测试 OneDrive 直连和恢复。尚未完成跨设备备份，暂不从图库删除项目。

| 要了解的内容 | 从这里开始 |
| --- | --- |
| 目标、保留规则和验收样例 | [需求与验收](docs/requirements.md) |
| 设备分工、传输路径和下一步测试 | [跨设备备份方案](docs/architecture.md) |
| 助手如何接手 | [协作约定](AGENTS.md) 和 [交接记录](../Handoff.md) |

Mac 和 Windows 共用仓库内的 `projects/photovault`。Mac 的 `private/osxphotos/` 保存个人交接文档和统计快照，已排除在 Git 之外。重跑脚本会在工具安装目录生成新报告。媒体、备份清单、日志和凭据留在仓库外。
