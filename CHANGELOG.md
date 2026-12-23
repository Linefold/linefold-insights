# Changelog

## 0.1.0 (unreleased)

- First version. Reads Claude Code and Codex sessions, clusters failed tool calls into findings, and drafts rules with
  `explain`. `apply` writes a rule into AGENTS.md (imported from CLAUDE.md) and tracks how often the mistake repeats
  after that. Incremental index: the first run reads 7.7 GB in 0.9 s, and later runs take 0.09 s.
- `--open` shows the report as a page: this week's worst mistakes first with one prompt to fix them all, the rest folded.
  A mistake opens in place. Filter by error, project or agent, and select several to copy one prompt or a Markdown table.
  Light or dark follows the system, with a button to switch.
  Plain JavaScript and CSS compiled into the binary; no build step.
- `apply` on a mistake that already has a rule replaces the rule and counts repeats from then.
