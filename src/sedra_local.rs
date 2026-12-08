//! Local SEDRA V index over already decompressed JSONL streams.
//! Release authentication and MCP configuration are separate layers.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Read};

const MAX_LINE: usize = 64 * 1024;
const MAX_TABLE: usize = 128 * 1024 * 1024;
const MAX_ROWS: usize = 200_000;

#[derive(Debug, Clone, Copy)]
pub enum MatchMode {
    Exact,
    ProviderKey,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SearchPage {
    pub total: usize,
    pub ids: Vec<u64>,
}

#[derive(Deserialize)]
struct Lexeme {
    id: u64,
    #[serde(rename = "syriac")]
    _syriac: Option<String>,
}

#[derive(Deserialize)]
struct Word {
    id: u64,
    lexeme_id: u64,
    syriac: Option<String>,
    syr_key: Option<String>,
    syriac_vocalized_east: Option<String>,
    syriac_vocalized_west: Option<String>,
}

pub struct LocalIndex {
    words: BTreeMap<u64, String>,
    lexemes: BTreeMap<u64, String>,
    exact: HashMap<String, Vec<u64>>,
    keys: HashMap<String, Vec<u64>>,
}

fn rows(mut input: impl BufRead, mut visit: impl FnMut(String) -> Result<()>) -> Result<()> {
    let mut total = 0;
    let mut count = 0;
    loop {
        let mut line = String::new();
        let size = (&mut input)
            .take((MAX_LINE + 1) as u64)
            .read_line(&mut line)
            .context("read local JSONL row")?;
        if size == 0 {
            break;
        }
        total += size;
        count += 1;
        ensure!(size <= MAX_LINE, "local row exceeds byte limit");
        ensure!(total <= MAX_TABLE, "local table exceeds byte limit");
        ensure!(count <= MAX_ROWS, "local table exceeds row limit");
        visit(line).with_context(|| format!("invalid local row {count}"))?;
    }
    ensure!(count > 0, "empty local table");
    Ok(())
}

fn add(index: &mut HashMap<String, Vec<u64>>, key: Option<String>, id: u64) {
    if let Some(key) = key.filter(|key| !key.is_empty()) {
        index.entry(key).or_default().push(id);
    }
}

impl LocalIndex {
    pub fn load(words: impl BufRead, lexemes: impl BufRead) -> Result<Self> {
        let mut index = Self {
            words: BTreeMap::new(),
            lexemes: BTreeMap::new(),
            exact: HashMap::new(),
            keys: HashMap::new(),
        };
        rows(lexemes, |line| {
            let row: Lexeme = serde_json::from_str(&line)?;
            ensure!(row.id > 0, "invalid lexeme ID");
            ensure!(
                index.lexemes.insert(row.id, line).is_none(),
                "duplicate lexeme ID"
            );
            Ok(())
        })?;
        rows(words, |line| {
            let row: Word = serde_json::from_str(&line)?;
            ensure!(row.id > 0, "invalid word ID");
            ensure!(
                index.lexemes.contains_key(&row.lexeme_id),
                "dangling word lexeme ID"
            );
            ensure!(
                index.words.insert(row.id, line).is_none(),
                "duplicate word ID"
            );
            add(&mut index.exact, row.syriac, row.id);
            add(&mut index.exact, row.syriac_vocalized_east, row.id);
            add(&mut index.exact, row.syriac_vocalized_west, row.id);
            add(&mut index.keys, row.syr_key, row.id);
            Ok(())
        })?;
        for ids in index.exact.values_mut().chain(index.keys.values_mut()) {
            ids.sort_unstable();
            ids.dedup();
        }
        Ok(index)
    }

    pub fn word(&self, id: u64) -> Option<Value> {
        self.words.get(&id).and_then(|row| serde_json::from_str(row).ok())
    }

    pub fn lexeme(&self, id: u64) -> Option<Value> {
        self.lexemes.get(&id).and_then(|row| serde_json::from_str(row).ok())
    }

    pub fn search(
        &self,
        query: &str,
        mode: MatchMode,
        offset: usize,
        limit: usize,
    ) -> Result<SearchPage> {
        ensure!(
            !query.trim().is_empty() && query.chars().count() <= 256,
            "invalid local search query"
        );
        ensure!((1..=50).contains(&limit), "invalid local page limit");
        let index = match mode {
            MatchMode::Exact => &self.exact,
            MatchMode::ProviderKey => &self.keys,
        };
        let ids = index.get(query).map_or(&[][..], Vec::as_slice);
        Ok(SearchPage {
            total: ids.len(),
            ids: ids.iter().skip(offset).take(limit).copied().collect(),
        })
    }
}
