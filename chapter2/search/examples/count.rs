fn count(query: &str, text: &str) -> usize {
    let mut total = 0;
    for line in text.lines() {
        if line.contains(query) {
            total += 1;
        }
    }
    total
}

fn main() {
    let text = "并发入门\n借用\n并发实验";
    println!("命中 {} 行", count("并发", text));
}
