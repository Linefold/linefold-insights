// The HTML report: one self-contained file. Rust works out the data (each mistake's priority, status, activity, projects,
// tools) and embeds it as JSON; ui/app.js draws the page from it (groups, filter, selection, the open mistake),
// styled by ui/app.css on the design system's tokens. Font, styles, icons and script are all inlined: the file is the app.
use crate::{now, store, Finding};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

const CSS: &str = concat!(include_str!("../ui/tokens.css"), include_str!("../ui/app.css"));
const JS: &str = concat!(include_str!("../ui/icons.js"), include_str!("../ui/app.js"));
/// In <head>, so the page never flashes the other theme; ui/app.js has the button that changes it
const THEME: &str = r#"(()=>{let t;try{t=localStorage.getItem("linefold-insights:theme")}catch{}document.documentElement.dataset.theme=t==="light"||t==="dark"?t:matchMedia("(prefers-color-scheme: light)").matches?"light":"dark"})()"#;
const INTER: &[u8] = include_bytes!("../ui/InterVariable.woff2");
const DAY: i64 = 86400;

pub struct Page<'a> { pub index: &'a store::Index, pub findings: &'a [Finding], pub rules: &'a [store::Rule], pub days: i64, pub since: i64, pub elapsed: f64 }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Data { generated: i64, days: i64, since: i64, sessions: usize, by_source: Vec<(&'static str, usize)>, elapsed: f64, findings: Vec<Item> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: String, sig: String, samples: Vec<String>, sessions: usize, count: usize, first: i64, last: i64, first_ever: i64,
    /// sessions per day across the window, oldest first
    per_day: Vec<usize>,
    sources: Vec<(&'static str, usize)>, projects: Vec<(String, usize)>, status: Status, priority: u8, rule: Option<RuleOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuleOut { text: String, added: i64, file: String, repeats: usize }

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status { New, Repeating, Quiet, Ruled }

/// New: first seen on this machine in the last week, no rule. Repeating: seen this week, or its rule did not stop it.
/// Quiet: not seen this week, no rule. Ruled: a rule was added and it has not come back since.
pub fn status(first_ever: i64, last: i64, rule_repeats: Option<usize>, now: i64) -> Status {
    let week = now - 7 * DAY;
    match rule_repeats {
        Some(0) => Status::Ruled,
        Some(_) => Status::Repeating,
        None if first_ever >= week => Status::New,
        None if last >= week => Status::Repeating,
        None => Status::Quiet,
    }
}

/// 1 urgent … 4 low, from the share of the window's sessions it broke (with a floor, so a light user's two sessions are
/// not "urgent"); one level lower when it has not happened this week. ponytail: fixed thresholds, tune with real users.
pub fn priority(sessions: usize, total: usize, last: i64, now: i64) -> u8 {
    let share = sessions as f64 / total.max(1) as f64;
    let p = if sessions >= 5 && share >= 0.01 { 1 } else if sessions >= 3 && share >= 0.003 { 2 } else if sessions >= 3 && share >= 0.001 { 3 } else { 4 };
    if last >= now - 7 * DAY { p } else { (p + 1).min(4) }
}

pub fn render(p: &Page) -> String {
    let now = now();
    let home = crate::home().to_string_lossy().into_owned();
    let in_window: Vec<_> = p.index.files.values().filter(|e| e.mtime >= p.since).collect();
    let mut by_source: BTreeMap<&'static str, usize> = BTreeMap::new();
    for e in &in_window { *by_source.entry(e.source.label()).or_default() += 1 }
    let days = p.days.max(1) as usize;
    let first_day = now / DAY - (days as i64 - 1);

    let findings = p.findings.iter().map(|f| {
        let mut per_day = vec![HashSet::new(); days];
        for (path, ts) in &f.hits { if let Some(d) = usize::try_from(ts / DAY - first_day).ok().filter(|d| *d < days) { per_day[d].insert(path); } }
        let mut sources: HashMap<&'static str, usize> = HashMap::new();
        let mut projects: HashMap<String, usize> = HashMap::new();
        for s in &f.sessions {
            let Some(e) = p.index.files.get(s.as_path()) else { continue };
            *sources.entry(e.source.label()).or_default() += 1;
            if let Some(cwd) = e.cwd.as_deref() { *projects.entry(project(cwd).to_string()).or_default() += 1 }
        }
        let rule = p.rules.iter().find(|r| r.sig == f.sig).map(|r| RuleOut { text: r.text.clone(), added: r.added,
            file: r.file.display().to_string().replace(&home, "~"), repeats: repeats_since(p.index, r) });
        Item {
            id: f.id.clone(), sig: f.sig.clone(), samples: f.samples.iter().map(|s| s.replace(&home, "~")).collect(),
            sessions: f.sessions.len(), count: f.count, first: f.first, last: f.last, first_ever: f.first_ever,
            per_day: per_day.iter().map(HashSet::len).collect(), sources: sorted(sources), projects: sorted(projects),
            status: status(f.first_ever, f.last, rule.as_ref().map(|r| r.repeats), now),
            priority: priority(f.sessions.len(), in_window.len(), f.last, now), rule,
        }
    }).collect();

    let data = Data { generated: now, days: p.days, since: p.since, sessions: in_window.len(), by_source: by_source.into_iter().collect(), elapsed: p.elapsed, findings };
    // '<' as \u003c: the JSON can never close its <script>
    let json = serde_json::to_string(&data).expect("data serializes").replace('<', "\\u003c");
    format!(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Insights · Linefold</title><script>{THEME}</script><style>{css}</style></head><body><div id="app"></div><noscript>This report needs JavaScript.</noscript>
<script type="application/json" id="data">{json}</script><script>{JS}</script></body></html>"#, css = CSS.replace("__INTER__", &base64(INTER)))
}

fn sorted<K: Ord>(m: HashMap<K, usize>) -> Vec<(K, usize)> {
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

pub fn repeats_since(index: &store::Index, r: &store::Rule) -> usize {
    index.files.values().flat_map(|e| &e.occ).filter(|o| o.sig == r.sig && o.ts > r.added).count()
}

/// The repository a session ran in: a worktree's repository ("linear-re-linefold-worktrees/claude-code/<id>/ash-12" → "linear-re",
/// "app/.claude/worktrees/x" → "app"), else the folder's name
pub fn project(cwd: &str) -> &str {
    let parts: Vec<&str> = cwd.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    for (i, part) in parts.iter().enumerate() {
        if *part == "worktrees" && i >= 2 && parts[i - 1] == ".claude" { return parts[i - 2] }
        if let Some(repo) = part.strip_suffix("-worktrees") {
            // "<repo>-worktrees" or "<repo>-<tool>-worktrees"
            return repo.rsplit_once('-').filter(|(_, tool)| ["linefold", "linear", "claude", "codex", "cursor"].contains(tool)).map(|(r, _)| r).unwrap_or(repo);
        }
    }
    parts.last().copied().unwrap_or("unknown")
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { out.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encodes_and_names_projects() {
        assert_eq!(base64(b"Man"), "TWFu"); assert_eq!(base64(b"Ma"), "TWE="); assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(project("/Users/x/Documents/linear-re-linefold-worktrees/claude-code/0d05/ash-1182"), "linear-re");
        assert_eq!(project("/Users/x/Documents/linear-re-worktrees/ash-1"), "linear-re");
        assert_eq!(project("/Users/x/app/.claude/worktrees/feat"), "app");
        assert_eq!(project("/Users/x/Documents/orca"), "orca");
    }

    #[test]
    fn status_and_priority() {
        let now = 100 * DAY;
        assert_eq!(status(now - DAY, now, None, now), Status::New);
        assert_eq!(status(now - 30 * DAY, now - DAY, None, now), Status::Repeating);
        assert_eq!(status(now - 30 * DAY, now - 9 * DAY, None, now), Status::Quiet);
        assert_eq!(status(now - 30 * DAY, now - DAY, Some(0), now), Status::Ruled);
        assert_eq!(status(now - 30 * DAY, now - DAY, Some(3), now), Status::Repeating);
        // 3,126 sessions: 1% is 32
        assert_eq!(priority(290, 3126, now, now), 1);
        assert_eq!(priority(31, 3126, now, now), 2);
        assert_eq!(priority(5, 3126, now, now), 3);
        assert_eq!(priority(2, 3126, now, now), 4);
        assert_eq!(priority(290, 3126, now - 8 * DAY, now), 2, "not this week: one lower");
        // a light user: 40 sessions
        assert_eq!(priority(5, 40, now, now), 1);
        assert_eq!(priority(2, 40, now, now), 4, "two sessions is never urgent");
    }
}
