# Paperdesk 设计说明

[第四章课程](README.md) · [演示步骤](demo.md) · [集成测试](paperdesk/tests/library.rs)

## 需求与边界

目标用户是在本机管理文献的单个学习者。核心流程是导入、填写题录、按页批注、检索、打开原文、恢复备份。应用不上传文档。文件系统保存 PDF，SQLite 保存记录和路径，内存索引可以重建。导入时以文件名作为标题，作者与年份由人补录。检索范围是题录、标签和笔记，PDF 正文解析、OCR、自动识别 DOI 与云同步均留作扩展。

## 模块之间如何协作

```mermaid
flowchart LR
    A["桌面窗口 Desk"] --> B["Catalog 筛选与索引"]
    A --> C["Library 存取与事务"]
    A --> D["导入工作线程"]
    D --> E["独立的 Library 连接"]
    D --> F["note-index 目录扫描"]
    D -->|进度与结果| A
    B --> G["WordIndex 文献编号"]
    C --> H[("SQLite 文件")]
    E --> H
    A --> I["系统 PDF 阅读器"]
    C --> J["本地 JSON 备份"]
```

| 模块 | 输入与输出 | 可以独立测试的职责 |
| --- | --- | --- |
| [领域模型和查询](paperdesk/src/lib.rs) | Paper、Filter → 命中列表 | 日期与页码校验、子串与整词、标签和区间组合 |
| [存储](paperdesk/src/database.rs) | 文献、文件路径 ↔ 数据库 | 去重、事务更新、导出及恢复 |
| [导入](paperdesk/src/import.rs) | 目录 → Progress | 逐项处理，累计重复与失败，回调进度 |
| [界面](paperdesk/src/main.rs) | 键盘和按钮 → 命令 | 草稿、选择、状态消息、接收线程进度 |
| [第三章索引](../chapter3/indexer/src/lib.rs) | 文本 → 有序位置集合 | 按空白分词、去重和目录遍历 |

## 数据模型

```mermaid
erDiagram
    PAPERS ||--o{ TAGS : has
    PAPERS ||--o{ NOTES : has
    PAPERS {
        INTEGER id PK
        TEXT path UK
        TEXT title
        TEXT author
        TEXT year
        TEXT status
        TEXT last_read
    }
    TAGS {
        INTEGER paper_id PK,FK
        TEXT name PK
    }
    NOTES {
        INTEGER paper_id PK,FK
        INTEGER position PK
        INTEGER page
        TEXT quote
        TEXT comment
    }
```

以 [schema.sql](paperdesk/src/schema.sql) 为准。文献编号在重新关联时保持不变。标签按文献和标签名去重，笔记按文献与列表顺序区分，因此同页可以有多条批注。日期使用可按字典序比较的 `YYYY-MM-DD`，未读日期用空串。`last_read` 由用户填写或点击“记为今天阅读”更新，仅打开原文不会改动它。

## 后台导入及一致性

```mermaid
sequenceDiagram
    participant UI as 窗口
    participant Worker as 工作线程
    participant DB as SQLite
    UI->>Worker: 传入目录和数据库路径
    Worker->>Worker: 扫描 PDF 路径
    Worker-->>UI: 已处理 0 和总数
    loop 每个文件
        Worker->>DB: 按规范化路径插入，冲突时跳过
        Worker-->>UI: 新进度
    end
    Worker-->>UI: 新增、重复、警告
    UI->>DB: 重新读取全部文献
    UI->>UI: 重建词表并应用当前筛选
```

递归扫描跳过软链接。导入时各文件独立提交，某一份失败不影响其余文献。保存一篇文献时将主体、标签和笔记放进同一事务。恢复整库时采用更强的整体约束，任何一篇失败，全部回滚。导出先写临时文件并拒绝覆盖已有目标。桌面版需显式保存，退出前应处理未保存的编辑。

## 故障、限制与改进

| 情况 | 当前行为 | 可以验证或改进的方向 |
| --- | --- | --- |
| 同一路径重复导入 | 跳过，原笔记保留 | 同一内容在不同路径会视作两篇，可增加内容哈希 |
| 文件移动或丢失 | 保留题录，显示重新关联入口 | 给所有缺失文件增加批量修复入口 |
| 无效页码或日期 | 保存失败，旧数据仍在 | 页码只检查大于零，尚未读取 PDF 总页数 |
| 导入中断 | 先前成功的文件已提交 | 重试通过唯一路径去重 |
| 备份损坏或非空目标 | 恢复失败，保持原库不变 | 为将来的版本编写迁移函数 |
| 文献数量增多 | 读取全部记录、逐篇加载子表、保存后重建索引 | 分页、批量读取子表、后台增量索引和基准测试 |

核心设计服务于单用户小型本地文献库。多个窗口同时编辑同一文献时没有版本冲突检测。系统阅读器仅打开文档，不负责跳转页码。
