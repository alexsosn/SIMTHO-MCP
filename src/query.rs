//! Offline candidate CQL construction using attributes reported in published SIMTHO research.
//! Live compatibility and result semantics have not been independently verified.
use schemars::JsonSchema;
use serde::Deserialize;

const MAX_QUERY_CHARS: usize = 512;
const MAX_PHRASE_WORDS: usize = 12;

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryKind {
    /// Exact printed surface form (word), including supplied marks.
    Word,
    /// Reduced surface form (lc); supply letters without marks.
    ReducedWord,
    /// Dictionary lemma; does not guarantee complete morphological coverage.
    Lemma,
    /// Adjacent exact surface forms, without inserted punctuation.
    Phrase,
    /// Adjacent reduced surface forms; supply letters without marks.
    ReducedPhrase,
    /// Raw CQL, previewed without parsing or executing.
    Cql,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QueryInput {
    pub kind: QueryKind,
    /// Syriac literal or phrase, or candidate raw CQL.
    pub text: String,
}

pub(crate) fn is_letter(c: char) -> bool {
    matches!(c, '\u{0710}' | '\u{0712}'..='\u{072f}' | '\u{074d}'..='\u{074f}')
}

pub(crate) fn literal(word: &str, reduced: bool) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(is_letter)
        && chars.all(|c| {
            is_letter(c)
                || (!reduced
                    && matches!(
                        c,
                        '\u{0711}' | '\u{0730}'..='\u{074a}' | '\u{0307}' | '\u{0308}'
                    ))
        })
}

pub fn preview(input: &QueryInput) -> Result<String, &'static str> {
    let text = input.text.trim();
    if text.is_empty() || input.text.chars().count() > MAX_QUERY_CHARS {
        return Err("Query must contain 1–512 characters.");
    }
    if input.text.chars().any(char::is_control) {
        return Err("Control characters are not permitted.");
    }
    match input.kind {
        QueryKind::Cql => Ok(text.to_owned()),
        QueryKind::Word | QueryKind::ReducedWord | QueryKind::Lemma => {
            let reduced = matches!(input.kind, QueryKind::ReducedWord);
            if !literal(text, reduced) {
                return Err("Expected one Syriac literal; reduced mode requires unmarked letters.");
            }
            let attribute = match input.kind {
                QueryKind::Word => "word",
                QueryKind::ReducedWord => "lc",
                _ => "lemma",
            };
            Ok(format!("[{attribute}=\"{text}\"]"))
        }
        QueryKind::Phrase | QueryKind::ReducedPhrase => {
            let reduced = matches!(input.kind, QueryKind::ReducedPhrase);
            let attribute = if reduced { "lc" } else { "word" };
            let words: Vec<_> = text.split_whitespace().collect();
            if words.len() > MAX_PHRASE_WORDS || !words.iter().all(|word| literal(word, reduced)) {
                return Err(
                    "Expected at most 12 Syriac literals; reduced mode requires unmarked letters.",
                );
            }
            Ok(words
                .iter()
                .map(|word| format!("[{attribute}=\"{word}\"]"))
                .collect::<Vec<_>>()
                .join(""))
        }
    }
}

/// Metadata conditions are ANDed within the same document structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MetadataField {
    DocumentId,
    Author,
    WorkingTitle,
    Period,
    Genre,
    Translation,
}

impl MetadataField {
    fn name(self) -> &'static str {
        match self {
            Self::DocumentId => "id",
            Self::Author => "Author",
            Self::WorkingTitle => "WorkingTitle",
            Self::Period => "Period",
            Self::Genre => "Genre",
            Self::Translation => "Translation",
        }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct MetadataFilter {
    pub field: MetadataField,
    /// Exact provider value. Letters, digits, spaces, colon, hyphen, underscore and apostrophes.
    pub value: String,
}

pub fn filtered_literal(
    input: &QueryInput,
    filters: &[MetadataFilter],
) -> Result<String, &'static str> {
    if filters.is_empty() {
        return preview(input);
    }
    if matches!(input.kind, QueryKind::Cql) || filters.len() > 3 {
        return Err(
            "Metadata filters require a typed lexical query and at most three conditions; use explicit CQL for advanced combinations.",
        );
    }
    let base = preview(input)?;
    let mut clauses = Vec::new();
    for (index, filter) in filters.iter().enumerate() {
        let v = &filter.value;
        if v.trim() != v
            || v.chars().count() > 128
            || !v.chars().any(char::is_alphanumeric)
            || !v
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | ':' | '-' | '_' | '\'' | '’'))
            || filters[..index].iter().any(|f| f.field == filter.field)
        {
            return Err(
                "Metadata filters require distinct fields and safe exact values; use expert CQL for other punctuation or regex.",
            );
        }
        clauses.push(format!("{}=\"{}\"", filter.field.name(), v));
    }
    let cql = format!("{base} within <doc {}/>", clauses.join(" & "));
    if cql.chars().count() > MAX_QUERY_CHARS {
        return Err("Combined query exceeds 512 characters.");
    }
    Ok(cql)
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
        assert_eq!(
            query(QueryKind::ReducedWord, "ܐܣܛܠܐ"),
            Ok("[lc=\"ܐܣܛܠܐ\"]".into())
        );
    }

    #[test]
    fn phrase_preserves_marks_and_order() {
        assert_eq!(
            query(QueryKind::Phrase, "ܡܠܟ̈ܐ  ܕܐܠܗܐ"),
            Ok("[word=\"ܡܠܟ̈ܐ\"][word=\"ܕܐܠܗܐ\"]".into())
        );
        assert_eq!(
            query(QueryKind::Word, "ܒܝܬܗ\u{0307}"),
            Ok("[word=\"ܒܝܬܗ\u{0307}\"]".into())
        );
    }

    #[test]
    fn reduced_queries_require_explicit_unmarked_input() {
        assert_eq!(
            query(QueryKind::ReducedPhrase, "ܡܠܬܐ ܕܐܠܗܐ"),
            Ok("[lc=\"ܡܠܬܐ\"][lc=\"ܕܐܠܗܐ\"]".into())
        );
        assert!(query(QueryKind::ReducedWord, "ܡܠܟ̈ܐ").is_err());
        assert!(query(QueryKind::ReducedPhrase, "ܡܠܟ̈ܐ ܕܐܠܗܐ").is_err());
        assert!(query(QueryKind::Word, "\u{0730}ܐ").is_err());
    }

    #[test]
    fn invalid_literals_and_bounds() {
        for text in ["", "ܐ.*", "ܐ\"\u{005d}", "ܐ ܒ", "abc", "\u{0730}"] {
            assert!(query(QueryKind::Word, text).is_err());
        }
        assert!(query(QueryKind::Cql, &"x".repeat(513)).is_err());
        assert!(query(QueryKind::Cql, "x\ny").is_err());
        assert!(query(QueryKind::Word, "\nܐ").is_err());
        assert!(query(QueryKind::Word, &format!("{}ܐ", " ".repeat(512))).is_err());
        assert!(query(QueryKind::Phrase, &["ܐ"; 13].join(" ")).is_err());
    }

    #[test]
    fn cql_is_previewed_not_validated() {
        assert_eq!(
            query(QueryKind::Cql, " [word=\"ܐ.*\"] "),
            Ok("[word=\"ܐ.*\"]".into())
        );
    }
    #[test]
    fn typed_filters_compile_to_same_document_constraints() {
        let input = QueryInput {
            kind: QueryKind::Word,
            text: "ܕܪܕ".into(),
        };
        let filters = [
            MetadataFilter {
                field: MetadataField::DocumentId,
                value: "Nars:Hom".into(),
            },
            MetadataFilter {
                field: MetadataField::Author,
                value: "Narsai".into(),
            },
        ];
        assert_eq!(
            filtered_literal(&input, &filters).unwrap(),
            "[word=\"ܕܪܕ\"] within <doc id=\"Nars:Hom\" & Author=\"Narsai\"/>"
        );
        assert!(
            filtered_literal(
                &QueryInput {
                    kind: QueryKind::Cql,
                    text: "[]".into()
                },
                &filters
            )
            .is_err()
        );
        assert!(filtered_literal(&input, &[filters[0].clone(), filters[0].clone()]).is_err());
        for v in ["", ".*", "a.b", "a\"b", "a\\b", " a", "a\nb"] {
            assert!(
                filtered_literal(
                    &input,
                    &[MetadataFilter {
                        field: MetadataField::Author,
                        value: v.into()
                    }]
                )
                .is_err()
            );
        }
    }
}
