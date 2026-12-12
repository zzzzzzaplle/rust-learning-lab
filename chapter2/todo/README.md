# 2.3 · 不会随程序退出而消失的待办清单

[上一个项目](../search/README.md) · [第二章](../README.md) · [进入第三章](../../chapter3/README.md)

前两个程序的中间结果在退出时就消失了。现在试着在两次运行之间记住一件事。我们的第一个用例是“添加读论文、添加做实验、只完成做实验”。

## 第一次 · 先用内存做一张表

```zsh
cargo new exercises/my_todo --vcs none
```

在 `exercises/my_todo/src/main.rs` 里写下这段完整的小例子。先猜哪一行改了任务，再运行。

```rust
#[derive(Debug)]
struct Task {
    id: u64,
    title: String,
    done: bool,
}

#[derive(Default)]
struct List {
    tasks: Vec<Task>,
}

impl List {
    fn add(&mut self, title: String) {
        let id = self.tasks.len() as u64 + 1;
        self.tasks.push(Task { id, title, done: false });
    }

    fn finish(&mut self, id: u64) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = true;
        Some(task)
    }

    fn show(&self) {
        for task in &self.tasks {
            println!("{} {} {}", task.id, task.title, task.done);
        }
    }
}

fn main() {
    let mut list = List::default();
    list.add(String::from("读论文"));
    list.add(String::from("做实验"));
    println!("{:?}", list.finish(2));
    list.show();
}
```

```zsh
cargo run --manifest-path exercises/my_todo/Cargo.toml
```

`struct` 描述数据，`impl` 把方法与类型关联起来。`Default` 为清单提供默认值，空的 `Vec` 就是起点。`push` 接收一条完整任务，标题的所有权也随之进入容器。简单版本还没有删除，暂时可以按数量加一编号。

### 把 self 想清楚

| 调用时做什么 | 写法 | 调用结束后发生什么 |
| --- | --- | --- |
| 查看清单 | `fn show(&self)` | 借来查看，之后仍能使用清单 |
| 添加任务 | `fn add(&mut self, title: String)` | 独占借用期间能改变清单，结束后仍可使用 |
| 把清单拆成任务列表 | `fn into_tasks(self) -> Vec<Task> { self.tasks }` | 按值接收这个清单，原来的 `list` 不能再拿去调用 `show` |

Java 会隐式提供 `this`，Python 实例方法通常写出 `self`。Rust 还明确区分当前方法以什么方式接收实例。把 `show` 改成 `fn show(self)`，在 `main` 连续调用它两次，读一遍第二次的报错，再改回去。

`iter_mut` 一个个借出可修改的任务。`find` 找到第一条满足条件的任务。如果没有匹配，`?` 让这个返回 `Option` 的函数立刻返回 `None`。试试完成编号 99，确认原来两项都没变。再看 [社区代码](https://github.com/Rushclin/todo-cli/blob/master/src/todo.rs#L26-L58) 中的 `add` 和 `list`。

## 第二次 · 保存到 JSON

```zsh
cargo add serde --features derive --manifest-path exercises/my_todo/Cargo.toml
cargo add serde_json --manifest-path exercises/my_todo/Cargo.toml
```

在文件顶部加入 `use serde::{Serialize, Deserialize};`。把 `Task` 前的属性改为 `#[derive(Debug, Serialize, Deserialize)]`，把 `List` 前的改为 `#[derive(Default, Serialize, Deserialize)]`。这两项让编译器为结构体生成“转换为数据”和“从数据还原”的代码。

先在 `main` 末尾加一行 `println!("{}", serde_json::to_string_pretty(&list).unwrap());`，找出第二条任务的 `done`。这里只用于观察。接着把整个 `main` 换成下面的版本，让读写出错时可以返回原因。

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::{fs, io::ErrorKind};
    let path = ".lab/my-tasks.json";
    fs::create_dir_all(".lab")?;
    let mut list: List = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == ErrorKind::NotFound => List::default(),
        Err(e) => return Err(e.into()),
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("add") if args.len() == 2 => list.add(args[1].clone()),
        Some("done") if args.len() == 2 => {
            list.finish(args[1].parse()?).ok_or("编号不存在")?;
        }
        Some("list") => { list.show(); return Ok(()); }
        _ => return Err("请用 add 标题、done 编号或 list".into()),
    }
    fs::write(path, serde_json::to_vec_pretty(&list)?)?;
    Ok(())
}
```

第一次没有文件时允许创建空清单。已有文件读不懂时直接报告错误，否则一次保存就可能清掉以前的任务。`args[1]` 是从参数列表借出的内容，示例用了 `clone` 得到独立的标题。

```zsh
cargo run --manifest-path exercises/my_todo/Cargo.toml -- add "读论文"
cargo run --manifest-path exercises/my_todo/Cargo.toml -- add "做实验"
cargo run --manifest-path exercises/my_todo/Cargo.toml -- done 2
cargo run --manifest-path exercises/my_todo/Cargo.toml -- list
```

如果是新清单，第一项应为 `false`，第二项为 `true`。重新运行最后一条命令，输出应该保持一致。已有数据时先列出任务，按实际编号完成。

## 第三次 · 从小例子过渡到工程

打开 [库代码](src/lib.rs) 和 [命令入口](src/main.rs)。依次找出四处变化。

1. 用现有最大编号加一，检查溢出，拒绝空白标题。
2. `items(&self) -> &[Task]` 返回切片，外面可以查看，不能随意插入。
3. 同目录先写临时文件再替换，降低写入中断导致原文件残缺的风险。这个入门程序按单进程使用。
4. 命令行增加 `list --open`。先试着自己写，提示，循环遇到已完成任务时可使用 `continue`。

```zsh
cargo run -p todo --example memory
cargo run -p todo -- add "读第 8 页"
cargo run -p todo -- list --open
cargo test -p todo
```

参考程序使用 `.lab/tasks.json`，与练习文件分开。测试在临时目录里重建清单，验证错误编号、重启和损坏的 JSON。

**结课题**　为自己的清单增加 `rename 编号 新标题`。先写三个预期，分别处理已有编号、未知编号和全空格标题。上交时指出哪一处需要 `&mut self`，哪一处只需要 `&self`。
