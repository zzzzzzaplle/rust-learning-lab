/// 返回借自原文的行，行号从 1 开始。
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let mut hits = Vec::new();
    if query.is_empty() {
        return hits;
    }
    for (index, line) in contents.lines().enumerate() {
        if line.contains(query) {
            hits.push((index + 1, line));
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_original_line_numbers() {
        let body = "并发并发\r\n\r\n并发编程\n";
        assert_eq!(search("并发", body), vec![(1, "并发并发"), (3, "并发编程")]);
    }
    #[test]
    fn no_matches() {
        assert!(search("rust", "Rust").is_empty());
        assert!(search("", "anything").is_empty());
    }
}
