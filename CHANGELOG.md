# Changelog

## 0.1.0 (unreleased)

- First version. Reads Claude Code and Codex sessions, clusters failed tool calls into findings, and drafts rules with
  `explain`. `apply` writes a rule into AGENTS.md (imported from CLAUDE.md) and tracks how often the mistake repeats
  after that. Incremental index: the first run reads 7.7 GB in 0.9 s, and later runs take 0.09 s.
- `--open` is an app: the findings as Linefold's issue list, with priority and status, grouping, ordering, filters,
  display options, a details peek, bulk select, and a selection bar that copies one prompt to draft the rules (or a
  Markdown table). Plain JavaScript and CSS compiled into the binary; no build step.
