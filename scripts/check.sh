#!/usr/bin/env bash
# 从任意目录运行。自动检查只使用临时数据，不打开桌面窗口。
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/rust-learning-lab.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
export TODO_PATH="$scratch/tasks.json"

cargo fmt --all -- --check
cargo test --locked --workspace --all-features --all-targets
cargo build --locked --workspace --all-features
run_lab() {
    cargo run --locked --quiet -p "$@"
}

run_lab reading > "$scratch/reading"
grep -F '第 9 页' "$scratch/reading"
printf 'abc\n20\n60\n42\n' | run_lab guess -- 42 > "$scratch/guess"
grep -F '有效猜测 3 次' "$scratch/guess"
run_lab line-search -- 并发 resources/notes/rust.txt > "$scratch/search"
grep -F '1 | Rust 并发 笔记' "$scratch/search"
grep -F '3 | 并发编程 需要 实验' "$scratch/search"
if run_lab line-search -- Rust "$scratch/absent" 2>"$scratch/error"; then
    echo '错误路径应返回非零退出状态' >&2
    exit 1
fi
grep -F 'absent' "$scratch/error" >/dev/null
run_lab todo -- add 读论文
run_lab todo -- add 做实验
run_lab todo -- done 2
run_lab todo -- list --open > "$scratch/open"
test "$(cat "$scratch/open")" = '[ ] #1 读论文'
for n in 1 2 4; do
    run_lab note-index -- resources/notes "$n" Rust 并发 > "$scratch/query-$n"
done
cmp "$scratch/query-1" "$scratch/query-2"
cmp "$scratch/query-1" "$scratch/query-4"
grep -F 'resources/notes/week2/reading.md:2' "$scratch/query-1"
run_lab paperdesk --example sample -- "$scratch/pdfs"
run_lab paperdesk --example demo -- "$scratch/pdfs"
echo '六个项目检查完成。'
