// Finding session files, parsing the bytes added since the last run, and turning error text into signatures.
use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source { ClaudeCode, Codex }

impl Source {
    pub fn label(self) -> &'static str { match self { Source::ClaudeCode => "Claude Code", Source::Codex => "Codex" } }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Occurrence { pub sig: String, pub sample: String, pub ts: i64 }

/// Every session file under the sources' folders, with its source
pub fn discover(home: &Path) -> Vec<(PathBuf, Source)> {
    let mut out = Vec::new();
    walk(&home.join(".claude/projects"), Source::ClaudeCode, &mut out);
    walk(&home.join(".codex/sessions"), Source::Codex, &mut out);
    out
}

fn walk(dir: &Path, source: Source, out: &mut Vec<(PathBuf, Source)>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() { walk(&p, source, out) } else if p.extension().is_some_and(|x| x == "jsonl") { out.push((p, source)) }
    }
}

pub struct Parsed { pub occ: Vec<Occurrence>, pub offset: u64, pub cwd: Option<String> }

/// Parse a file from `offset` to its last complete line: the occurrences, the new offset, and the session's working folder
/// (its first `"cwd"`, both sources write one)
pub fn parse_from(path: &Path, source: Source, offset: u64) -> std::io::Result<Parsed> {
    let mut f = fs::File::open(path)?;
    f.seek(SeekFrom::Start(offset))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    let Some(end) = memchr::memrchr(b'\n', &buf) else { return Ok(Parsed { occ: Vec::new(), offset, cwd: None }) };
    let buf = &buf[..=end];
    let needle = match source { Source::ClaudeCode => &b"\"is_error\":true"[..], Source::Codex => &b"\"function_call_output\""[..] };
    let finder = memmem::Finder::new(needle);
    let mut out = Vec::new();
    for line in buf.split(|&b| b == b'\n') {
        if finder.find(line).is_none() { continue } // the cheap filter: almost every line stops here
        let Ok(v) = serde_json::from_slice::<Value>(line) else { continue };
        let ts = v["timestamp"].as_str().and_then(iso_secs).unwrap_or(0);
        for text in match source { Source::ClaudeCode => claude_errors(&v), Source::Codex => codex_errors(&v) } {
            if let Some((sig, sample)) = analyse(&text) { out.push(Occurrence { sig, sample, ts }) }
        }
    }
    Ok(Parsed { occ: out, offset: offset + end as u64 + 1, cwd: first_cwd(buf) })
}

fn first_cwd(buf: &[u8]) -> Option<String> {
    let at = memmem::find(buf, b"\"cwd\":\"")? + 7;
    let len = memchr::memchr(b'"', &buf[at..])?;
    String::from_utf8(buf[at..at + len].to_vec()).ok().filter(|c| !c.is_empty())
}

fn claude_errors(v: &Value) -> Vec<String> {
    let Some(blocks) = v["message"]["content"].as_array() else { return Vec::new() };
    blocks.iter().filter(|b| b["is_error"] == true).map(|b| match &b["content"] {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts.iter().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }).collect()
}

fn codex_errors(v: &Value) -> Vec<String> {
    let p = &v["payload"];
    if p["type"] != "function_call_output" { return Vec::new() }
    let Some(output) = p["output"].as_str() else { return Vec::new() };
    // Older Codex: {"output": "...", "metadata": {"exit_code": N}}
    if let Ok(inner) = serde_json::from_str::<Value>(output) {
        if let Some(code) = inner["metadata"]["exit_code"].as_i64() {
            return if code != 0 { vec![inner["output"].as_str().unwrap_or("").to_string()] } else { Vec::new() };
        }
    }
    // Current Codex: a header ("Process exited with code N") then "Output:\n…"
    let Some(i) = output.find("Process exited with code ") else { return Vec::new() };
    let code = output[i + 25..].split(|c: char| !c.is_ascii_digit()).next().unwrap_or("0");
    if code == "0" { return Vec::new() }
    vec![output.split_once("Output:\n").map(|(_, o)| o).unwrap_or("").to_string()]
}

/// The error as a person reads it: a JSON error body's ({"error": "…"}) message, ANSI colours stripped
pub fn readable(text: &str) -> String {
    let text = strip_ansi(text);
    match serde_json::from_str::<Value>(text.trim()) {
        Ok(v) => [&v["error"]["message"], &v["error"], &v["message"]].iter().find_map(|x| x.as_str()).map(str::to_string).unwrap_or(text),
        Err(_) => text,
    }
}

/// The first line that says something, with paths, numbers and ids masked. None when there is nothing to match on.
#[cfg(test)]
pub fn signature(text: &str) -> Option<String> { analyse(text).map(|(sig, _)| sig) }

/// The signature and the line it came from as written (the example a report shows: the failure, not the command's whole output)
pub fn analyse(text: &str) -> Option<(String, String)> {
    let text = strip_ansi(text);
    if text.starts_with("The user doesn't want to proceed") || text.contains("[Request interrupted by user") { return None }
    let text = readable(&text);
    let raw: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("Exit code")).collect();
    // A line ending in ":" ("Fix these and call it again:") reads with the line after it
    let lines: Vec<String> = raw.iter().enumerate().map(|(i, l)| match raw.get(i + 1) {
        Some(next) if l.ends_with(':') && !l.starts_with("Traceback") => format!("{l} {next}"),
        _ => l.to_string(),
    }).collect();
    // A traceback's first line says nothing; its last line is the exception
    let candidates: Box<dyn Iterator<Item = &String>> =
        if lines.first().is_some_and(|l| l.starts_with("Traceback")) { Box::new(lines.iter().rev()) } else { Box::new(lines.iter()) };
    let masked: Vec<(String, &String)> = candidates.map(|l| (l.split_whitespace().map(mask).collect::<Vec<_>>().join(" "), l))
        .filter(|(s, _)| says_something(s)).collect();
    // Prefer the line that names the failure ("Error: Cannot find module") over stack noise ("throw err;")
    let named = masked.iter().find(|(s, _)| ["error", "not found", "no such", "denied", "failed", "cannot", "invalid", "refused", "timed out"]
        .iter().any(|w| s.to_lowercase().contains(w)));
    named.or(masked.first()).map(|(s, l)| (cut(s, 120), cut(l, 300)))
}

/// At least two words and some real letters once the masks are taken out (not "N", "<id>" or a bare file:line)
fn says_something(sig: &str) -> bool {
    let bare = sig.replace("<path>", "").replace("<id>", "");
    sig.split_whitespace().count() >= 2 && bare.chars().filter(|c| c.is_alphabetic() && *c != 'N').count() >= 4
}

fn mask(word: &str) -> String {
    let core = word.trim_matches(|c: char| "\"'`(),:;[]{}".contains(c));
    if core.starts_with('/') || core.starts_with("~/") || core.starts_with("./") || core.starts_with("../") {
        return word.replace(core, "<path>");
    }
    let hexish = core.len() >= 8 && core.chars().all(|c| c.is_ascii_hexdigit() || c == '-') && core.chars().any(|c| c.is_ascii_digit());
    if hexish { return word.replace(core, "<id>") }
    let mut out = String::with_capacity(word.len());
    let mut in_digits = false;
    for c in word.chars() {
        if c.is_ascii_digit() { if !in_digits { out.push('N') } in_digits = true } else { out.push(c); in_digits = false }
    }
    out
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' { for d in chars.by_ref() { if d.is_ascii_alphabetic() { break } } } else { out.push(c) }
    }
    out
}

pub fn cut(s: &str, max: usize) -> String {
    let s = s.trim();
    match s.char_indices().nth(max) { Some((i, _)) => format!("{}…", &s[..i]), None => s.to_string() }
}

/// "2026-12-11T03:24:58.624Z" → seconds since the epoch (UTC)
pub fn iso_secs(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d, hh, mm, ss) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    // days from civil (Howard Hinnant)
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146097 + doe - 719468) * 86400 + hh * 3600 + mm * 60 + ss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_match_across_paths_numbers_and_ids() {
        let a = signature("Exit code 1\n(eval):cd:1: no such file or directory: app").unwrap();
        let b = signature("Exit code 1\n(eval):cd:7: no such file or directory: app").unwrap();
        assert_eq!(a, b);
        assert_eq!(a, "(eval):cd:N: no such file or directory: app");
        assert_eq!(signature("cat: /Users/x/a.txt: No such file").unwrap(), "cat: <path>: No such file");
        assert_eq!(signature("session 8f3a9c2e-11 not found").unwrap(), "session <id> not found");
        assert_eq!(signature("Exit code 1"), None);
        assert_eq!(analyse("Exit code 1\nok line\n(eval):cd:1: no such file or directory: app\nmore").unwrap().1, "(eval):cd:1: no such file or directory: app");
        assert_eq!(signature("The user doesn't want to proceed with this tool use."), None);
        assert_eq!(signature("\x1b[31merror\x1b[0m: bad thing"), Some("error: bad thing".into()));
        assert_eq!(signature("8f3a9c2e11\n42"), None);
        assert_eq!(signature("Traceback (most recent call last):\n  File \"x.py\", line 3\nKeyError: 'name'").unwrap(), "KeyError: 'name'");
        assert_eq!(signature("node:internal/modules/run_main:123\n  throw err;\nError: Cannot find module 'x'").unwrap(), "Error: Cannot find module 'x'");
        assert_eq!(signature(r#"{"error":"Issue JAR-12 does not exist"}"#).unwrap(), "Issue JAR-N does not exist");
    }

    #[test]
    fn parses_both_sources() {
        let claude = serde_json::json!({"timestamp": "2026-12-11T03:24:58.624Z", "message": {"content": [
            {"type": "tool_result", "is_error": true, "content": "Exit code 127\nzsh: command not found: timeout"},
            {"type": "tool_result", "content": "fine"}]}});
        assert_eq!(claude_errors(&claude), vec!["Exit code 127\nzsh: command not found: timeout"]);
        let codex = serde_json::json!({"payload": {"type": "function_call_output",
            "output": "Chunk ID: a\nProcess exited with code 2\nOutput:\nls: x: No such file"}});
        assert_eq!(codex_errors(&codex), vec!["ls: x: No such file"]);
        let ok = serde_json::json!({"payload": {"type": "function_call_output", "output": "Process exited with code 0\nOutput:\nhi"}});
        assert!(codex_errors(&ok).is_empty());
        assert_eq!(iso_secs("1970-01-02T00:00:01Z"), Some(86401));
        assert_eq!(first_cwd(br#"{"a":1}
{"cwd":"/Users/x/linear-re","b":2}"#).as_deref(), Some("/Users/x/linear-re"));
    }
}
