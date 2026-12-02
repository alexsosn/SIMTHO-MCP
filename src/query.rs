//! Offline candidate CQL construction. The deployed attribute schema is unverified.
use schemars::JsonSchema;
use serde::Deserialize;

const MAX_QUERY_CHARS: usize = 512;
const MAX_PHRASE_WORDS: usize = 12;

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryKind {
    Word,
    Lemma,
    Phrase,
    Cql,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QueryInput {
    pub kind: QueryKind,
    /// Syriac literal for word/lemma/phrase, or candidate raw CQL.
    pub text: String,
}

fn literal(word: &str) -> bool {
    let is_letter =
        |c: char| matches!(c, '\u{0710}' | '\u{0712}'..='\u{072f}' | '\u{074d}'..='\u{074f}');
    !word.is_empty()
        && word.chars().any(is_letter)
        && word
            .chars()
            .all(|c| is_letter(c) || matches!(c, '\u{0730}'..='\u{074a}' | '\u{0308}'))
}

pub fn preview(input: &QueryInput) -> Result<String, &'static str> {
    let text = input.text.trim();
    if text.is_empty() || text.chars().count() > MAX_QUERY_CHARS {
        return Err("Query must contain 1–512 characters.");
    }
    if text.chars().any(char::is_control) {
        return Err("Control characters are not permitted.");
    }
    match input.kind {
        QueryKind::Cql => Ok(text.to_owned()),
        QueryKind::Word | QueryKind::Lemma => {
            if !literal(text) {
                return Err("Expected one Syriac literal without CQL metacharacters.");
            }
            let attribute = match input.kind {
                QueryKind::Word => "word",
                _ => "lemma",
            };
            Ok(format!("[{attribute}=\"{text}\"]"))
        }
        QueryKind::Phrase => {
            let words: Vec<_> = text.split_whitespace().collect();
            if words.len() > MAX_PHRASE_WORDS || !words.iter().all(|word| literal(word)) {
                return Err("Expected at most 12 Syriac words without CQL metacharacters.");
            }
            Ok(words
                .iter()
                .map(|word| format!("[word=\"{word}\"]"))
                .collect::<Vec<_>>()
                .join(""))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(kind: QueryKind, text: &str) -> Result<String, &'static str> {
        preview(&QueryInput {
            kind,
            text: text.into(),
        })
    }

    #[test]
    fn word_and_lemma_are_distinct() {
        assert_eq!(
            query(QueryKind::Word, "ܐܣܛܠܐ"),
            Ok("[word=\"ܐܣܛܠܐ\"]".into())
        );
        assert_eq!(
            query(QueryKind::Lemma, "ܐܣܛܠܐ"),
            Ok("[lemma=\"ܐܣܛܠܐ\"]".into())
        );
    }

    #[test]
    fn phrase_preserves_marks_and_order() {
        assert_eq!(
            query(QueryKind::Phrase, "ܡܠܟ̈ܐ  ܕܐܠܗܐ"),
            Ok("[word=\"ܡܠܟ̈ܐ\"][word=\"ܕܐܠܗܐ\"]".into())
        );
    }

    #[test]
    fn invalid_literals_and_bounds() {
        for text in ["", "ܐ.*", "ܐ\"\u{005d}", "ܐ ܒ", "abc", "\u{0730}"] {
            assert!(query(QueryKind::Word, text).is_err());
        }
        assert!(query(QueryKind::Cql, &"x".repeat(513)).is_err());
        assert!(query(QueryKind::Cql, "x\ny").is_err());
        assert!(query(QueryKind::Phrase, &["ܐ"; 13].join(" ")).is_err());
    }

    #[test]
    fn cql_is_previewed_not_validated() {
        assert_eq!(
            query(QueryKind::Cql, " [word=\"ܐ.*\"] "),
            Ok("[word=\"ܐ.*\"]".into())
        );
    }
}
