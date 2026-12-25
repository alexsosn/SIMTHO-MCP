//! Local SEDRA V word and lexeme index over a release the user downloaded.
//!
//! `open_release` checks the files against the release's own manifest. That shows they are
//! complete and unaltered since the manifest was written, not who wrote it. No network.
use anyhow::{Context, Result, bail, ensure};
use flate2::read::MultiGzDecoder;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

const MAX_LINE: usize = 64 * 1024;
const MAX_TABLE: usize = 128 * 1024 * 1024;
const MAX_ROWS: usize = 200_000;
const MAX_FILE: u64 = 32 * 1024 * 1024;
const MAX_MANIFEST: u64 = 1024 * 1024;
/// The only characters in `transliteration_cal` in release 5.0.
const CAL_LETTERS: &str = ")bgdhwzxTyklmns(pcqr$t ";
const MANIFESTS: [&str; 3] = ["release.json", "latest.json", "README.md"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchMode {
    /// The exact Syriac spelling, vocalized or not, as SEDRA stores it.
    Exact,
    /// SEDRA's letters-only key (`syr_key`); words only.
    ProviderKey,
    /// SEDRA's own CAL-code transliteration (`transliteration_cal`): consonants only.
    CalCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Word,
    Lexeme,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SearchPage {
    pub total: usize,
    pub ids: Vec<u64>,
}

#[derive(Deserialize)]
struct Lexeme {
    id: u64,
    syriac: Option<String>,
    syriac_vocalized: Option<String>,
    transliteration_cal: Option<String>,
}

#[derive(Deserialize)]
struct Word {
    id: u64,
    lexeme_id: u64,
    syriac: Option<String>,
    syr_key: Option<String>,
    syriac_vocalized_east: Option<String>,
    syriac_vocalized_west: Option<String>,
    transliteration_cal: Option<String>,
}

#[derive(Default)]
struct Table {
    rows: BTreeMap<u64, Box<str>>,
    exact: HashMap<String, Vec<u64>>,
    keys: HashMap<String, Vec<u64>>,
    cal: HashMap<String, Vec<u64>>,
}

#[derive(Default)]
pub struct LocalIndex {
    words: Table,
    lexemes: Table,
}

/// An index with the identity of the release it came from.
pub struct LocalRelease {
    pub index: LocalIndex,
    /// The release folder's name, such as `2026-12-20` or `v5.0`.
    pub release: String,
    pub source_url: String,
}

struct Entry {
    path: String,
    bytes: u64,
    rows: Option<u64>,
    sha256: String,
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
    // Some SEDRA 5.0 spellings have a stray space or no-break space at the edge.
    if let Some(key) = key.as_deref().map(str::trim).filter(|key| !key.is_empty()) {
        index.entry(key.to_owned()).or_default().push(id);
    }
}

impl Table {
    fn insert(&mut self, id: u64, line: &str) -> Result<()> {
        ensure!(id > 0, "invalid ID");
        ensure!(
            self.rows.insert(id, line.trim_end().into()).is_none(),
            "duplicate ID"
        );
        Ok(())
    }

    fn finish(&mut self) {
        let indexes = [&mut self.exact, &mut self.keys, &mut self.cal];
        for ids in indexes.into_iter().flat_map(HashMap::values_mut) {
            ids.sort_unstable();
            ids.dedup();
        }
    }
}

impl LocalIndex {
    pub fn load(words: impl BufRead, lexemes: impl BufRead) -> Result<Self> {
        let mut index = Self::default();
        let table = &mut index.lexemes;
        rows(lexemes, |line| {
            let row: Lexeme = serde_json::from_str(&line)?;
            table.insert(row.id, &line)?;
            add(&mut table.exact, row.syriac, row.id);
            add(&mut table.exact, row.syriac_vocalized, row.id);
            add(&mut table.cal, row.transliteration_cal, row.id);
            Ok(())
        })?;
        let (table, lexemes) = (&mut index.words, &index.lexemes);
        rows(words, |line| {
            let row: Word = serde_json::from_str(&line)?;
            ensure!(
                lexemes.rows.contains_key(&row.lexeme_id),
                "dangling word lexeme ID"
            );
            table.insert(row.id, &line)?;
            add(&mut table.exact, row.syriac, row.id);
            add(&mut table.exact, row.syriac_vocalized_east, row.id);
            add(&mut table.exact, row.syriac_vocalized_west, row.id);
            add(&mut table.keys, row.syr_key, row.id);
            add(&mut table.cal, row.transliteration_cal, row.id);
            Ok(())
        })?;
        index.words.finish();
        index.lexemes.finish();
        Ok(index)
    }

    fn table(&self, kind: RecordKind) -> &Table {
        match kind {
            RecordKind::Word => &self.words,
            RecordKind::Lexeme => &self.lexemes,
        }
    }

    /// The row as SEDRA published it.
    pub fn record(&self, kind: RecordKind, id: u64) -> Option<Value> {
        self.table(kind)
            .rows
            .get(&id)
            .and_then(|row| serde_json::from_str(row).ok())
    }

    pub fn count(&self, kind: RecordKind) -> usize {
        self.table(kind).rows.len()
    }

    pub fn search(
        &self,
        kind: RecordKind,
        query: &str,
        mode: MatchMode,
        offset: usize,
        limit: usize,
    ) -> Result<SearchPage> {
        let query = query.trim();
        ensure!(
            !query.is_empty() && query.chars().count() <= 256,
            "Supply a spelling of 1-256 characters."
        );
        ensure!((1..=50).contains(&limit), "limit must be 1-50.");
        ensure!(
            kind == RecordKind::Word || mode != MatchMode::ProviderKey,
            "SEDRA has no letters-only key for lexemes; use exact with the unvocalized headword."
        );
        if mode == MatchMode::CalCode
            && let Some(other) = query.chars().find(|c| !CAL_LETTERS.contains(*c))
        {
            bail!(
                "SEDRA's CAL code never contains {other:?}. It has the 22 Syriac consonants only: leave out vowels, points, homograph numbers and the part of speech of a CAL key."
            );
        }
        let table = self.table(kind);
        let index = match mode {
            MatchMode::Exact => &table.exact,
            MatchMode::ProviderKey => &table.keys,
            MatchMode::CalCode => &table.cal,
        };
        let ids = index.get(query).map_or(&[][..], Vec::as_slice);
        Ok(SearchPage {
            total: ids.len(),
            ids: ids.iter().skip(offset).take(limit).copied().collect(),
        })
    }
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit + 1).read_to_end(&mut body))
        .with_context(|| format!("read {}", path.display()))?;
    ensure!(
        body.len() as u64 <= limit,
        "{} is too large",
        path.display()
    );
    Ok(body)
}

/// SEDRA's `latest.json` and `release.json` list `files`; its README has the same table.
fn manifest_entries(text: &str, json: bool) -> Result<Vec<Entry>> {
    if json {
        let manifest: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .context("the manifest is not valid JSON")?;
        let files = manifest["files"]
            .as_array()
            .context("the manifest lists no files")?;
        return files
            .iter()
            .map(|file| {
                Ok(Entry {
                    path: file["path"].as_str().context("file path")?.to_owned(),
                    bytes: file["bytes"].as_u64().context("file size")?,
                    rows: file["rows"].as_u64(),
                    sha256: file["sha256"].as_str().context("file SHA-256")?.to_owned(),
                })
            })
            .collect();
    }
    Ok(text
        .lines()
        .filter_map(|line| {
            let cells: Vec<_> = line.split('|').map(|cell| cell.trim()).collect();
            let ["", path, rows, bytes, sha256, ""] = cells.as_slice() else {
                return None;
            };
            Some(Entry {
                path: path.strip_prefix('`')?.strip_suffix('`')?.to_owned(),
                bytes: bytes.parse().ok()?,
                rows: rows.parse().ok(),
                sha256: sha256.strip_prefix('`')?.strip_suffix('`')?.to_owned(),
            })
        })
        .collect())
}

/// Release folder and entry of a Sedra V table; `sedra4/` has files of the same names.
fn find_entry<'a>(entries: &'a [Entry], name: &str) -> Result<(&'a str, &'a Entry)> {
    let mut found = entries.iter().filter_map(|entry| {
        let folder = entry.path.strip_suffix(name)?.strip_suffix('/')?;
        (!folder.ends_with("/sedra4")).then_some((folder, entry))
    });
    let entry = found
        .next()
        .with_context(|| format!("the manifest does not list {name}"))?;
    ensure!(found.next().is_none(), "the manifest lists {name} twice");
    Ok(entry)
}

fn verified_table(folder: &Path, name: &str, entry: &Entry) -> Result<impl BufRead + use<>> {
    let body = read_bounded(&folder.join(name), MAX_FILE)?;
    ensure!(
        body.len() as u64 == entry.bytes,
        "{name} is {} bytes; the manifest says {}",
        body.len(),
        entry.bytes
    );
    let digest: String = Sha256::digest(&body)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    ensure!(
        digest.eq_ignore_ascii_case(&entry.sha256),
        "{name} does not match the manifest's SHA-256"
    );
    Ok(BufReader::new(MultiGzDecoder::new(std::io::Cursor::new(
        body,
    ))))
}

/// Verify and index `words.jsonl.gz` and `lexemes.jsonl.gz` in an unpacked SEDRA release.
pub fn open_release(folder: &Path) -> Result<LocalRelease> {
    let Some(manifest) = MANIFESTS
        .iter()
        .map(|name| folder.join(name))
        .find(|path| path.is_file())
    else {
        bail!(
            "{} has no SEDRA manifest (release.json, latest.json or README.md)",
            folder.display()
        );
    };
    open_with(folder, &manifest).with_context(|| format!("check against {}", manifest.display()))
}

fn open_with(folder: &Path, manifest: &Path) -> Result<LocalRelease> {
    let text = String::from_utf8(read_bounded(manifest, MAX_MANIFEST)?)
        .context("the manifest is not UTF-8")?;
    let entries = manifest_entries(&text, manifest.extension().is_some_and(|e| e == "json"))?;
    let (release_path, words) = find_entry(&entries, "words.jsonl.gz")?;
    let (lexemes_path, lexemes) = find_entry(&entries, "lexemes.jsonl.gz")?;
    ensure!(
        release_path == lexemes_path,
        "the manifest mixes two releases"
    );
    ensure!(
        release_path.starts_with('/')
            && !release_path.starts_with("//")
            && release_path
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)),
        "the manifest has an unexpected path: {release_path}"
    );
    let release = release_path
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .context("the manifest does not name its release")?;
    let index = LocalIndex::load(
        verified_table(folder, "words.jsonl.gz", words)?,
        verified_table(folder, "lexemes.jsonl.gz", lexemes)?,
    )?;
    for (kind, entry) in [(RecordKind::Word, words), (RecordKind::Lexeme, lexemes)] {
        ensure!(
            entry
                .rows
                .is_none_or(|rows| rows == index.count(kind) as u64),
            "the number of rows differs from the manifest"
        );
    }
    Ok(LocalRelease {
        index,
        release: release.to_owned(),
        source_url: format!("https://sedra.bethmardutho.org{release_path}/"),
    })
}
