use serde_json::{Value, json};

pub(super) fn parse_shortlog(output: &str, limit: usize) -> Vec<Value> {
    output
        .lines()
        .take(limit)
        .filter_map(|line| {
            let line = line.trim_start();
            let (count, name) = line.split_once('\t').or_else(|| {
                let mut parts = line.splitn(2, char::is_whitespace);
                Some((parts.next()?, parts.next()?.trim()))
            })?;
            Some(json!({
                "commits": count.trim().parse::<u64>().unwrap_or(0),
                "author": name.trim(),
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shortlog_authors() {
        let authors = parse_shortlog("  12\tAda Lovelace\n   3\tGrace Hopper\n", 20);
        assert_eq!(authors.len(), 2);
        assert_eq!(authors[0]["commits"], 12);
        assert_eq!(authors[0]["author"], "Ada Lovelace");
    }

    #[test]
    fn caps_shortlog_authors() {
        let authors = parse_shortlog("1\tA\n2\tB\n3\tC\n", 2);
        assert_eq!(authors.len(), 2);
    }
}
