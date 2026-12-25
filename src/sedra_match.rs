//! Candidate links from one CAL entry to lexemes of a local SEDRA release.
//!
//! A link says which evidence agrees. It never says that two entries are the same word.
use crate::sedra_local::{LocalIndex, MatchMode, RecordKind};
use anyhow::{Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// SEDRA's CAL code leaves these letters out, so equal codes can hide a different spelling.
const NOT_IN_CODE: [char; 3] = ['ܜ', 'ܖ', 'ܧ'];
const COMMON_WORDS: &str = " a an the to of in on or and be is with for from by as at one kind type sp spec unc unknown something someone s see also esp not some n m f pl sg adj vb etc e g i ";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    /// Same consonants, a shared word of the meaning, and no conflicting part of speech.
    Strong,
    /// Same consonants only, or a conflicting part of speech.
    Weak,
}

/// The parts of a CAL entry that are compared, as CAL-MCP returns them.
pub struct CalEntry<'a> {
    pub lemma_key: &'a str,
    pub headwords: &'a [String],
    pub part_of_speech: Option<&'a str>,
    pub gloss: Option<&'a str>,
}

/// A CAL headword as consonantal CAL code. CAL prints `mdyntˀ`; a verb's root is in capitals.
fn cal_code(headword: &str) -> Option<String> {
    let headword =
        headword.trim_matches(|c: char| c.is_whitespace() || matches!(c, '*' | '[' | ']'));
    let lower;
    let headword =
        if headword.chars().any(char::is_uppercase) && !headword.chars().any(char::is_lowercase) {
            lower = headword.to_lowercase();
            &lower
        } else {
            headword
        };
    let code: Option<String> = headword
        .chars()
        .map(|c| {
            Some(match c {
                'ˀ' | 'ʾ' | ')' => ')',
                'ˁ' | 'ʿ' | '(' => '(',
                'ḥ' | 'x' => 'x',
                'ṭ' | 'T' => 'T',
                'ṣ' | 'c' => 'c',
                'š' | '$' => '$',
                'ś' => 's',
                'b' | 'g' | 'd' | 'h' | 'w' | 'z' | 'y' | 'k' | 'l' | 'm' | 'n' | 's' | 'p'
                | 'q' | 'r' | 't' => c,
                _ => return None,
            })
        })
        .collect();
    code.filter(|code| !code.is_empty())
}

/// Content words of an English meaning, with simple endings removed.
fn meaning_words(text: &str) -> BTreeSet<String> {
    let mut plain = String::new();
    let mut tag = false;
    for c in text.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => {
                tag = false;
                plain.push(' ');
            }
            _ if tag => {}
            _ => plain.push(c.to_ascii_lowercase()),
        }
    }
    plain
        .split(|c: char| !c.is_ascii_lowercase())
        .filter(|word| word.len() >= 3 && !COMMON_WORDS.contains(&format!(" {word} ")))
        .map(|word| {
            ["ness", "ing", "ed", "es", "s", "ly"]
                .iter()
                .find_map(|end| word.strip_suffix(end).filter(|stem| stem.len() >= 3))
                .unwrap_or(word)
                .to_owned()
        })
        .collect()
}

fn cal_class(part_of_speech: &str) -> Option<&'static str> {
    let text = part_of_speech.trim().to_lowercase();
    [
        ("vb", "verb"),
        ("pn", "name"),
        ("gn", "name"),
        ("adj", "adjective"),
        ("adv", "adverb"),
        ("n", "noun"),
        ("v.n", "noun"),
    ]
    .into_iter()
    .find(|(start, _)| text.starts_with(start))
    .map(|(_, class)| class)
}

fn sedra_class(category: &str) -> Option<&'static str> {
    Some(match category {
        "verb" => "verb",
        "noun" | "substantive" => "noun",
        c if c.contains("proper") || c == "demonym" => "name",
        c if c.contains("adject") => "adjective",
        c if c.contains("adverb") => "adverb",
        _ => return None,
    })
}

/// Links in the form docs/interoperability.md describes, strong ones first.
pub fn links(index: &LocalIndex, entry: &CalEntry) -> Result<Vec<Value>> {
    ensure!(
        !entry.lemma_key.trim().is_empty() && entry.headwords.len() <= 20,
        "Supply a CAL lemma key and 1-20 headwords."
    );
    let codes: BTreeSet<_> = entry.headwords.iter().filter_map(|h| cal_code(h)).collect();
    if codes.is_empty() {
        bail!(
            "No usable headword. Copy `headwords` from CAL-MCP, such as mdyntˀ: consonants only, one word each, not the lemma key."
        );
    }
    let gloss = meaning_words(entry.gloss.unwrap_or_default());
    let class = entry.part_of_speech.and_then(cal_class);
    let mut ids = BTreeSet::new();
    for code in &codes {
        // No spelling in SEDRA 5.0 has more than 50 lexemes.
        let page = index.search(RecordKind::Lexeme, code, MatchMode::CalCode, 0, 50)?;
        ids.extend(page.ids);
    }
    let mut links = Vec::new();
    for id in ids {
        let Some(details) = index.details(RecordKind::Lexeme, id) else {
            continue;
        };
        if details["syriac"]
            .as_str()
            .is_some_and(|word| word.contains(NOT_IN_CODE))
        {
            continue;
        }
        let shared: BTreeSet<_> = details["meanings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|meaning| meaning["language"] == "English")
            .flat_map(|meaning| {
                ["prefix", "meaning", "postfix"]
                    .iter()
                    .filter_map(|part| meaning[part].as_str())
                    .flat_map(meaning_words)
                    .collect::<Vec<_>>()
            })
            .filter(|word| gloss.contains(word))
            .collect();
        let same_class = details["labels"]["category_type"]
            .as_str()
            .and_then(sedra_class)
            .zip(class)
            .map(|(sedra, cal)| sedra == cal);
        let mut evidence = vec!["same_consonants"];
        if !shared.is_empty() {
            evidence.push("shared_meaning_word");
        }
        if same_class == Some(true) {
            evidence.push("same_part_of_speech");
        }
        let strength = if shared.is_empty() || same_class == Some(false) {
            Strength::Weak
        } else {
            Strength::Strong
        };
        links.push((
            strength == Strength::Weak,
            json!({
                "from": {"ns": "cal.lemma", "id": entry.lemma_key},
                "to": {"ns": "sedra.lexeme", "id": id.to_string()},
                "relation": "same_spelling",
                "status": "candidate",
                "strength": strength,
                "evidence": evidence,
                "conflicts": if same_class == Some(false) { &["part_of_speech"][..] } else { &[] },
                "shared_words": shared,
                "lexeme": details,
            }),
        ));
    }
    links.sort_by_key(|(weak, _)| *weak);
    Ok(links.into_iter().map(|(_, link)| link).collect())
}
