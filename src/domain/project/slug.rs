/// 作品を URL で指す名前。`/works/{スラッグ}` のパスとパンくずに使う。
/// `Slug::from_text` を通ったものしか作れないので、URL を壊す文字は入らない。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

#[derive(Debug)]
pub enum SlugError {
    Empty,
    /// 英小文字・数字・ハイフン以外が入っている
    InvalidCharacter,
    /// 先頭か末尾がハイフン
    HyphenAtEdge,
    DoubledHyphen,
}

impl Slug {
    /// 英小文字・数字・ハイフンだけの 1 文字以上で、ハイフンは先頭・末尾・連続のどれでもないこと。
    pub fn from_text(text: &str) -> Result<Self, SlugError> {
        if text.is_empty() {
            return Err(SlugError::Empty);
        }
        if !text.chars().all(is_allowed) {
            return Err(SlugError::InvalidCharacter);
        }
        if text.starts_with('-') || text.ends_with('-') {
            return Err(SlugError::HyphenAtEdge);
        }
        if text.contains("--") {
            return Err(SlugError::DoubledHyphen);
        }
        Ok(Self(text.to_string()))
    }

    /// パスや表示に出す側がスラッグの文字列を読むためのもの。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_allowed(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_text_returns_slug_when_text_has_letters_digits_and_hyphens() {
        let text = "react-router-v8";

        let result = Slug::from_text(text);

        let Ok(slug) = result else {
            panic!("expected Ok, got an error");
        };
        assert_eq!(slug.as_str(), "react-router-v8");
    }

    #[test]
    fn from_text_fails_when_text_is_empty() {
        let result = Slug::from_text("");

        assert!(matches!(result, Err(SlugError::Empty)));
    }

    #[test]
    fn from_text_fails_when_text_has_uppercase() {
        let result = Slug::from_text("StacX");

        assert!(matches!(result, Err(SlugError::InvalidCharacter)));
    }

    #[test]
    fn from_text_fails_when_text_has_a_character_outside_the_set() {
        let result = Slug::from_text("my_work");

        assert!(matches!(result, Err(SlugError::InvalidCharacter)));
    }

    #[test]
    fn from_text_fails_when_text_starts_with_a_hyphen() {
        let result = Slug::from_text("-stacx");

        assert!(matches!(result, Err(SlugError::HyphenAtEdge)));
    }

    #[test]
    fn from_text_fails_when_text_ends_with_a_hyphen() {
        let result = Slug::from_text("stacx-");

        assert!(matches!(result, Err(SlugError::HyphenAtEdge)));
    }

    #[test]
    fn from_text_fails_when_text_has_doubled_hyphens() {
        let result = Slug::from_text("stacx--app");

        assert!(matches!(result, Err(SlugError::DoubledHyphen)));
    }
}
