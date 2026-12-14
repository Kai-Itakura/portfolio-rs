//! コンテナクエリを使っていないかを、ソースの文字列のまま調べる。
//! Tailwind のクラスは `view!` の中の文字列に書かれ、構文木の規則では見えないため、文字列で探す。

use std::path::Path;

use crate::violation::Violation;

/// コンテナクエリを表す書き方。CSS のプロパティと、Tailwind のクラス
const PATTERNS: [&str; 2] = ["container-type", "@container"];

pub fn check_text(path: &Path, source: &str) -> Vec<Violation> {
    source
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let pattern = PATTERNS.iter().find(|pattern| line.contains(*pattern))?;
            Some(Violation {
                path: path.to_path_buf(),
                line: index + 1,
                rule: "no-container-query",
                message: format!(
                    "`{pattern}` を使っている。レスポンシブは `@media` だけで書く（Tailwind なら `max-md:` / `max-sm:`）"
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_text_reports_line_when_source_has_container_type() {
        let source = "a {}\n.card { container-type: inline-size; }\n";

        let result = check_text(Path::new("app.css"), source);

        let [violation] = result.as_slice() else {
            panic!("expected one violation");
        };
        assert_eq!(violation.line, 2);
    }

    #[test]
    fn check_text_reports_line_when_source_has_tailwind_container_class() {
        let source = r#"<div class="@container p-4">"#;

        let result = check_text(Path::new("src/app.rs"), source);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn check_text_returns_nothing_when_source_uses_media_queries_only() {
        let source = r#"<div class="grid-cols-3 max-md:grid-cols-2">"#;

        let result = check_text(Path::new("src/app.rs"), source);

        assert!(result.is_empty());
    }
}
