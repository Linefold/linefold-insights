// The HTML report: one self-contained file (font, styles, icons inlined), Linefold's report page from its design system.
use crate::{ago, icons::icon, now, store, thousands, Finding};
use std::{collections::{BTreeMap, HashMap}, fmt::Write, path::Path};

const CSS: &str = concat!(include_str!("../ui/tokens.css"), include_str!("../ui/report.css"));
const INTER: &[u8] = include_bytes!("../ui/InterVariable.woff2");
const MAX_FINDINGS: usize = 25;

pub struct Page<'a> { pub index: &'a store::Index, pub findings: &'a [Finding], pub rules: &'a [store::Rule], pub days: i64, pub since: i64, pub elapsed: f64 }

pub fn render(p: &Page) -> String {
    let mut h = String::with_capacity(600_000);
    let css = CSS.replace("__INTER__", &base64(INTER));
    let sessions: Vec<_> = p.index.files.values().filter(|e| e.mtime >= p.since).collect();
    let failed: usize = p.index.files.values().map(|e| e.occ.iter().filter(|o| o.ts >= p.since).count()).sum();
    let affected = p.findings.iter().flat_map(|f| &f.sessions).collect::<std::collections::HashSet<_>>().len();
    let repeats: usize = p.rules.iter().map(|r| repeats_since(p.index, r)).sum();
    let project = |path: &Path| p.index.files.get(path).and_then(|e| e.cwd.as_deref()).map(project).unwrap_or("unknown").to_string();

    let _ = write!(h, r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Insights · Linefold</title><style>{css}</style></head><body><div class="shell"><div class="frame">
<div class="topbar"><div class="crumbs">{logo}<span class="small medium c-muted">Linefold</span><span class="sep small">›</span><span class="small medium c-title">Insights</span></div>
<a class="btn secondary sm iconRight" href="https://linefold.app">Open Linefold{open}</a></div>
<main class="scroll"><div class="column">"#, logo = icon("Linefold"), open = icon("ArrowUpRight"));

    // header
    let mut by_source: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &sessions { *by_source.entry(e.source.label()).or_default() += 1 }
    let sources = by_source.keys().copied().collect::<Vec<_>>().join(" · ");
    let _ = write!(h, r#"<header class="header"><div class="tile">{tile}</div><h1 class="title">The mistakes your agents keep repeating</h1>
<div class="properties"><span class="prop">{cal}Last {days} days</span><span class="prop">{agents}{sources}</span><span class="prop">{views}{n} sessions</span><span class="prop">{bolt}Read in {el:.2}s, on this machine</span></div></header>"#,
        tile = icon("BarGraph"), cal = icon("Calendar"), agents = icon("AIAgents"), views = icon("Views"), bolt = icon("Bolt"), days = p.days, sources = esc(&sources),
        n = thousands(sessions.len()), el = p.elapsed);

    // stats
    let stats = [("Sessions", thousands(sessions.len())), ("Failed calls", thousands(failed)), ("Mistakes", thousands(p.findings.len())),
        ("Affected", thousands(affected)), ("Rules", thousands(p.rules.len())), ("Repeats", thousands(repeats))];
    h.push_str(r#"<div class="stats">"#);
    for (label, value) in stats { let _ = write!(h, r#"<div class="stat"><span class="small c-muted nowrap">{label}</span><span class="title3 c-title tnum nowrap">{value}</span></div>"#); }
    h.push_str("</div>");

    // at a glance (also the summary to share: no paths, no project names)
    if let Some(top) = p.findings.first() {
        let share = format!("My coding agents repeated {} mistakes across {} sessions in {} days. The worst: \"{}\", in {} sessions. Found with linefold-insights.",
            thousands(p.findings.len()), thousands(sessions.len()), p.days, top.sig, thousands(top.sessions.len()));
        let pct = if sessions.is_empty() { 0 } else { affected * 100 / sessions.len() };
        let _ = write!(h, r#"<section class="glance"><div class="glanceHead">{ai}<h2 class="small medium c-muted" style="margin:0">At a glance</h2>
<button class="btn borderless sm withIcon end" data-copy="{share}">{copy}<span>Copy summary</span></button></div>
<p><span class="label">Worst.</span> <span class="c-title">“{sig}”</span> failed in {n} sessions, {c}× in all.</p>
<p><span class="label">Spread.</span> {f} mistakes repeated across {a} sessions, {pct}% of the sessions in these {days} days.</p>
<p><span class="label">Fix.</span> {fix}</p></section>"#,
            ai = icon("AiWriting"), copy = icon("Copy"), share = esc(&share), sig = esc(&top.sig), n = thousands(top.sessions.len()), c = thousands(top.count),
            f = thousands(p.findings.len()), a = thousands(affected), days = p.days,
            fix = if p.rules.is_empty() { "No rules yet. Each rule goes into AGENTS.md, which every agent reads, and every run after counts whether the mistake comes back.".to_string() }
                  else { format!("{} rules added; their mistakes repeated {} times since.", p.rules.len(), thousands(repeats)) });
    }

    // findings
    let _ = write!(h, r#"<section class="section" id="mistakes"><div class="sectionHead">{i}<h2>Repeated mistakes</h2><span class="small c-faint tnum">{n}</span></div>
<p class="lead">Failed tool calls with the same error in two or more sessions, most sessions first. Paths, numbers and ids are masked to match them.</p>"#,
        i = icon("ConstructionBarrier"), n = thousands(p.findings.len()));
    if p.findings.is_empty() { h.push_str(r#"<p class="empty">No mistake repeated across sessions. Nothing to fix.</p>"#) }
    for f in p.findings.iter().take(MAX_FINDINGS) {
        let rule = p.rules.iter().find(|r| r.sig == f.sig);
        let _ = write!(h, r#"<div class="item" id="f-{id}"><div class="itemHead"><h3 class="itemTitle">{sig}</h3><span class="small c-muted nowrap tnum">{s} sessions · {c}×</span></div>
{code}"#,
            id = f.id, sig = esc(&f.sig), s = thousands(f.sessions.len()), c = thousands(f.count),
            // the example as written only when it says more than the title (what the masks hid)
            code = if f.samples[0] == f.sig { String::new() } else { format!(r#"<div class="code"><pre>{s}</pre><button class="btn borderless sm iconOnly copy roomy" aria-label="Copy" title="Copy" data-copy="{s}">{c}</button></div>"#, s = esc(&f.samples[0]), c = icon("Copy")) });
        if let Some(r) = rule {
            let n = repeats_since(p.index, r);
            let _ = write!(h, r#"<div class="quote" {attr}>{i}<span class="small c-base">Rule added {when}: {text} <span class="c-muted">· {n} repeats since</span></span></div>"#,
                attr = if n == 0 { "data-ok" } else { "data-again" }, i = icon("CheckMark"), when = ago(r.added), text = esc(&r.text));
        }
        let mut projects: HashMap<String, usize> = HashMap::new();
        for s in &f.sessions { *projects.entry(project(s)).or_default() += 1 }
        let mut projects: Vec<_> = projects.into_iter().collect();
        projects.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        h.push_str(r#"<div class="itemFoot"><div class="chips">"#);
        for src in &f.sources { let _ = write!(h, r#"<span class="chip">{}</span>"#, esc(src)); }
        for (name, n) in projects.iter().take(2) { let _ = write!(h, r#"<span class="chip">{} <span class="c-muted tnum">{n}</span></span>"#, esc(name)); }
        if projects.len() > 2 { let _ = write!(h, r#"<span class="mini c-muted">+{}</span>"#, projects.len() - 2); }
        let _ = write!(h, r#"<span class="mini c-muted">last {}</span></div>"#, ago(f.last));
        if rule.is_none() {
            let _ = write!(h, r#"<div class="actions"><button class="btn borderless sm withIcon" data-copy="linefold-insights explain {id}">{bolt}<span>Draft a rule</span></button>
<button class="btn borderless sm withIcon" data-copy="linefold-insights apply {id} &quot;&quot;">{copy}<span>Copy apply command</span></button></div>"#,
                id = f.id, bolt = icon("Bolt"), copy = icon("Copy"));
        }
        h.push_str("</div></div>");
    }
    if p.findings.len() > MAX_FINDINGS { let _ = write!(h, r#"<p class="empty">…and {} more. Fix the top ones first.</p>"#, p.findings.len() - MAX_FINDINGS); }
    h.push_str("</section>");

    // rules
    let _ = write!(h, r#"<section class="section" id="rules"><div class="sectionHead">{i}<h2>Rules</h2><span class="small c-faint tnum">{n}</span></div>"#, i = icon("CheckMark"), n = p.rules.len());
    if p.rules.is_empty() {
        h.push_str(r#"<p class="lead">Rules you add with <span class="mono">linefold-insights apply</span> show here, with how often their mistake came back.</p>"#);
    }
    for r in p.rules {
        let n = repeats_since(p.index, r);
        let _ = write!(h, r#"<div class="item"><div class="itemHead"><h3 class="itemTitle">{text}</h3><span class="small {cls} nowrap tnum">{n} repeats since</span></div>
<p class="small c-muted">Added {when} to <span class="mono">{file}</span>, for “{sig}”</p></div>"#,
            text = esc(&r.text), cls = if n == 0 { "c-muted" } else { "c-title" }, when = ago(r.added), file = esc(&r.file.display().to_string()), sig = esc(&r.sig));
    }
    h.push_str("</section>");

    // charts
    let mut per_day = vec![0usize; 14];
    let today = now() / 86400;
    for e in p.index.files.values() { for o in &e.occ { let d = today - o.ts / 86400; if (0..14).contains(&d) { per_day[13 - d as usize] += 1 } } }
    let mut by_project: HashMap<String, usize> = HashMap::new();
    for f in p.findings { for s in &f.sessions { *by_project.entry(project(s)).or_default() += 1 } }
    let mut by_project: Vec<_> = by_project.into_iter().collect();
    by_project.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let by_source: Vec<(String, usize)> = by_source.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let _ = write!(h, r#"<section class="section" id="numbers"><div class="sectionHead">{i}<h2>The numbers</h2></div><div class="charts">"#, i = icon("BarGraph"));
    columns(&mut h, "Failed tool calls per day, last 14 days", &per_day, today);
    rows(&mut h, "Repeated mistakes by project (sessions)", &by_project[..by_project.len().min(8)]);
    rows(&mut h, "Sessions by agent", &by_source);
    h.push_str("</div></section>");

    // the way to Linefold
    let _ = write!(h, r#"<section class="cta">{logo}<div><p class="medium c-title">Your teammates' agents repeat these too</p>
<p class="small c-muted">This report sees one laptop. Linefold shares each rule with the whole team's agents and counts the repeats across all of them.</p></div>
<a class="btn primary iconRight" href="https://linefold.app">Share rules with your team{arrow}</a></section>"#, logo = icon("Linefold"), arrow = icon("ArrowUpRight"));

    h.push_str(r#"</div></main></div></div><script>
document.addEventListener("click", async e => {
  const b = e.target.closest("[data-copy]"); if (!b) return;
  try { await navigator.clipboard.writeText(b.dataset.copy); } catch { const t = document.createElement("textarea"); t.value = b.dataset.copy; document.body.append(t); t.select(); document.execCommand("copy"); t.remove(); }
  const label = b.querySelector("span"); const was = label && label.textContent;
  b.style.minWidth = b.offsetWidth + "px"; // "Copied" is shorter: hold the button's width so nothing moves
  b.setAttribute("data-copied", ""); if (label) label.textContent = "Copied";
  clearTimeout(b._t); b._t = setTimeout(() => { b.removeAttribute("data-copied"); if (label) label.textContent = was; b.style.minWidth = ""; }, 1200);
});
</script></body></html>"#);
    h
}

fn columns(h: &mut String, title: &str, values: &[usize], today: i64) {
    let top = values.iter().copied().max().unwrap_or(0).max(1);
    let _ = write!(h, r#"<div class="chart"><h3>{}</h3><div><div class="cols">"#, esc(title));
    for v in values {
        let _ = write!(h, r#"<div class="col" title="{v}"><span class="mini c-muted tnum">{label}</span><div class="colBar" style="height:calc((100% - 20px) * {r:.3})"></div></div>"#,
            label = if *v > 0 { thousands(*v) } else { String::new() }, r = *v as f64 / top as f64);
    }
    h.push_str(r#"</div><div class="colLabels">"#);
    for i in 0..values.len() {
        let day = today - (values.len() - 1 - i) as i64; // days since the epoch; 1970-01-01 was a Thursday
        let _ = write!(h, r#"<span class="mini c-muted">{}</span>"#, ["T", "F", "S", "S", "M", "T", "W"][day.rem_euclid(7) as usize]);
    }
    h.push_str("</div></div></div>");
}

fn rows(h: &mut String, title: &str, rows: &[(String, usize)]) {
    let top = rows.iter().map(|r| r.1).max().unwrap_or(0).max(1);
    let _ = write!(h, r#"<div class="chart"><h3>{}</h3>"#, esc(title));
    if rows.is_empty() { h.push_str(r#"<span class="small c-muted">Nothing yet</span></div>"#); return }
    h.push_str(r#"<div class="rows">"#);
    for (label, v) in rows {
        let _ = write!(h, r#"<div class="row"><span class="small c-base truncate" title="{l}">{l}</span><div class="track"><div class="bar" style="width:{w:.1}%"></div></div><span class="small c-muted tnum right">{n}</span></div>"#,
            l = esc(label), w = (*v as f64 / top as f64 * 100.0).max(2.0), n = thousands(*v));
    }
    h.push_str("</div></div>");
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

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() { match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), '\'' => o.push_str("&#39;"), c => o.push(c) } }
    o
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
    fn escapes_and_encodes() {
        assert_eq!(esc(r#"<a href="x">&'"#), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
        assert_eq!(base64(b"Man"), "TWFu"); assert_eq!(base64(b"Ma"), "TWE="); assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(project("/Users/x/Documents/linear-re-linefold-worktrees/claude-code/0d05/ash-1182"), "linear-re");
        assert_eq!(project("/Users/x/Documents/linear-re-worktrees/ash-1"), "linear-re");
        assert_eq!(project("/Users/x/app/.claude/worktrees/feat"), "app");
        assert_eq!(project("/Users/x/Documents/orca"), "orca");
    }
}
