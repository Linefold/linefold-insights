// The incremental index (each session file's size, mtime, how far it was read, its occurrences) and the rules.
// Both live in ~/.linefold-insights/ and never leave the machine.
use crate::scan::{self, Occurrence, Source};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf, time::UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
pub struct FileEntry { pub source: Source, pub len: u64, pub mtime: i64, pub offset: u64, pub cwd: Option<String>, pub occ: Vec<Occurrence> }

#[derive(Default, Serialize, Deserialize)]
pub struct Index { pub version: u32, pub files: HashMap<PathBuf, FileEntry> }

// ponytail: bump when signature() changes meaning, so old occurrences are parsed again
const INDEX_VERSION: u32 = 6;

#[derive(Clone, Serialize, Deserialize)]
pub struct Rule { pub id: String, pub sig: String, pub text: String, pub added: i64, pub file: PathBuf }

pub fn dir() -> PathBuf { crate::home().join(".linefold-insights") }

impl Index {
    pub fn load() -> Index {
        fs::read(dir().join("index.json")).ok()
            .and_then(|b| serde_json::from_slice::<Index>(&b).ok())
            .filter(|i| i.version == INDEX_VERSION)
            .unwrap_or(Index { version: INDEX_VERSION, files: HashMap::new() })
    }

    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(dir())?;
        let tmp = dir().join("index.json.tmp");
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, dir().join("index.json")) // never leave a half-written index
    }

    /// Read only what changed since the last run. Returns how many files were (re)read.
    pub fn refresh(&mut self, files: Vec<(PathBuf, Source)>) -> usize {
        let jobs: Vec<_> = files.into_iter().filter_map(|(path, source)| {
            let meta = fs::metadata(&path).ok()?;
            let len = meta.len();
            let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
            let prev = self.files.get(&path);
            if prev.is_some_and(|e| e.len == len && e.mtime == mtime) { return None }
            // Appended to: read from where we stopped. Shrunk or rewritten: read it all again.
            let resume = prev.filter(|e| len >= e.offset).map(|e| e.offset).unwrap_or(0);
            Some((path, source, len, mtime, resume))
        }).collect();
        let n = jobs.len();
        let parsed: Vec<_> = jobs.into_par_iter().filter_map(|(path, source, len, mtime, resume)| {
            let p = scan::parse_from(&path, source, resume).ok()?;
            Some((path, source, len, mtime, resume, p))
        }).collect();
        for (path, source, len, mtime, resume, p) in parsed {
            let entry = self.files.entry(path).or_insert(FileEntry { source, len, mtime, offset: 0, cwd: None, occ: Vec::new() });
            if resume == 0 { entry.occ.clear(); entry.cwd = None }
            entry.occ.extend(p.occ);
            if entry.cwd.is_none() { entry.cwd = p.cwd }
            let offset = p.offset;
            (entry.len, entry.mtime, entry.offset) = (len, mtime, offset);
        }
        n
    }

    pub fn prune(&mut self, live: &[PathBuf]) {
        let live: std::collections::HashSet<_> = live.iter().collect();
        self.files.retain(|p, _| live.contains(p));
    }
}

pub fn load_rules() -> Vec<Rule> {
    fs::read(dir().join("rules.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save_rules(rules: &[Rule]) -> std::io::Result<()> {
    fs::create_dir_all(dir())?;
    fs::write(dir().join("rules.json"), serde_json::to_vec_pretty(rules)?)
}
