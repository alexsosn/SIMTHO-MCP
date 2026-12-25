//! Optional tables of a local SEDRA release: meanings, roots, etymologies and code labels.
//!
//! Every relation here is a column SEDRA documents. Nothing is matched by spelling.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

pub const GLOSSES: &str = "glosses";
pub const ETYMOLOGIES: &str = "etymologies";

/// Lookup tables, and the columns that hold their IDs.
const LABELS: [(&str, &[&str]); 11] = [
    ("languages", &["language_id"]),
    ("category_types", &["category_type_id"]),
    ("stems", &["stem_id"]),
    ("tenses", &["tense_id"]),
    ("numbers", &["number_id", "suffix_number_id"]),
    ("persons", &["person_id", "suffix_person_id"]),
    ("genders", &["gender_id", "suffix_gender_id"]),
    ("states", &["state_id"]),
    ("kaylos", &["kaylo_id", "derived_kaylo_id"]),
    ("sources", &["source_id"]),
    (
        "vowels",
        &[
            "vowel1_id",
            "vowel2_id",
            "vowel3_id",
            "vowel4_id",
            "perfect_vowel_id",
            "imperfect_vowel_id",
            "imperative_vowel_id",
        ],
    ),
];

pub fn label_tables() -> impl Iterator<Item = &'static str> {
    LABELS.iter().map(|(table, _)| *table)
}

#[derive(Deserialize)]
struct Label {
    id: u64,
    name: Option<String>,
    abbreviation: Option<String>,
    full_name: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Gloss {
    #[serde(skip_serializing)]
    lexeme_id: u64,
    language_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    prefix: Option<String>,
    meaning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    postfix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verb_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kaylo_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gender_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    number_id: Option<u64>,
    source_id: Option<u64>,
    #[serde(skip)]
    folded: String,
}

#[derive(Deserialize, Serialize)]
struct Etymology {
    #[serde(skip_serializing)]
    lexeme_id: u64,
    language_id: Option<u64>,
    source_word: Option<String>,
    meaning: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
}

#[derive(Default)]
pub struct Details {
    labels: HashMap<&'static str, HashMap<u64, String>>,
    glosses: BTreeMap<u64, Vec<Gloss>>,
    etymologies: BTreeMap<u64, Vec<Etymology>>,
}

/// Lowercase words between single spaces, without SEDRA's HTML tags.
fn fold(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        let (before, tag) = rest.split_at(start);
        plain.push_str(before);
        let Some(end) = tag.find('>') else {
            rest = tag;
            break;
        };
        plain.push(' ');
        rest = &tag[end + 1..];
    }
    plain.push_str(rest);
    let mut folded = String::from(" ");
    for word in plain
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        folded.push_str(word);
        folded.push(' ');
    }
    folded
}

impl Details {
    pub fn add_label(&mut self, table: &'static str, line: &str) -> Result<()> {
        let row: Label = serde_json::from_str(line)?;
        // Sources have an abbreviation and a long, marked-up title.
        let label = row.name.or(row.abbreviation).or(row.full_name);
        if let Some(label) = label {
            self.labels.entry(table).or_default().insert(row.id, label);
        }
        Ok(())
    }

    pub fn add_gloss(&mut self, line: &str, known: impl Fn(u64) -> bool) -> Result<()> {
        let mut gloss: Gloss = serde_json::from_str(line)?;
        ensure!(known(gloss.lexeme_id), "dangling gloss lexeme ID");
        gloss.folded = fold(gloss.meaning.as_deref().unwrap_or_default());
        self.glosses.entry(gloss.lexeme_id).or_default().push(gloss);
        Ok(())
    }

    pub fn add_etymology(&mut self, line: &str, known: impl Fn(u64) -> bool) -> Result<()> {
        let row: Etymology = serde_json::from_str(line)?;
        ensure!(known(row.lexeme_id), "dangling etymology lexeme ID");
        self.etymologies.entry(row.lexeme_id).or_default().push(row);
        Ok(())
    }

    /// Lexemes with the query's words, whole and in that order, in one meaning.
    pub fn with_meaning(&self, query: &str) -> Result<Vec<u64>> {
        let query = fold(query);
        ensure!(query.len() > 1, "Supply at least one word of the meaning.");
        Ok(self
            .glosses
            .iter()
            .filter(|(_, glosses)| glosses.iter().any(|gloss| gloss.folded.contains(&query)))
            .map(|(id, _)| *id)
            .collect())
    }

    /// The names behind a row's `*_id` columns.
    pub fn labels(&self, row: &Value) -> Map<String, Value> {
        let mut found = Map::new();
        for (table, columns) in LABELS {
            let Some(names) = self.labels.get(table) else {
                continue;
            };
            for column in columns {
                if let Some(name) = row[column].as_u64().and_then(|id| names.get(&id)) {
                    found.insert(column.trim_end_matches("_id").to_owned(), json!(name));
                }
            }
        }
        found
    }

    /// Rows with each `*_id` replaced by its name where the lookup table is loaded.
    fn named<T: Serialize>(&self, rows: Option<&Vec<T>>) -> Vec<Value> {
        rows.into_iter()
            .flatten()
            .filter_map(|row| serde_json::to_value(row).ok())
            .map(|mut row| {
                let labels = self.labels(&row);
                if let Some(fields) = row.as_object_mut() {
                    for name in labels.keys() {
                        fields.remove(&format!("{name}_id"));
                    }
                    fields.extend(labels);
                }
                row
            })
            .collect()
    }

    pub fn meanings(&self, lexeme: u64) -> Vec<Value> {
        self.named(self.glosses.get(&lexeme))
    }

    pub fn etymologies(&self, lexeme: u64) -> Vec<Value> {
        self.named(self.etymologies.get(&lexeme))
    }
}
