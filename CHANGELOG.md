# Changelog

## 0.1.0 (unreleased)

- First version. Reads Claude Code and Codex sessions, clusters failed tool calls into findings, and drafts rules with
  `explain`. `apply` writes a rule into AGENTS.md (imported from CLAUDE.md) and tracks how often the mistake repeats
  after that. Incremental index: the first run reads 7.7 GB in 0.9 s, and later runs take 0.09 s.
