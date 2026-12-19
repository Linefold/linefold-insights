# linefold-insights

The mistakes your coding agents keep repeating, across Claude Code and Codex, and the rules that stop them.

```sh
npx @linefold/insights      # report: last 30 days (or npm i -g @linefold/insights, then linefold-insights)
linefold-insights --open    # the same report as a page in your browser
linefold-insights explain 9ab8a0                  # draft a rule with your own claude / codex CLI
linefold-insights apply 9ab8a0 "Check pwd before cd into app/"   # writes ./AGENTS.md
```

- **Fast.** The first run reads every session file (7.7 GB in 0.9 s on an M3 Pro). After that it reads only the bytes added
  since the last run (0.09 s).
- **No model needed to find mistakes.** Failed tool calls are clustered by their error text, with paths, numbers, and ids masked.
- **Closes the loop.** `apply` writes the rule into AGENTS.md, which Codex, Cursor, and others read, and adds an import of it
  to CLAUDE.md for Claude Code. Later reports show how many times the mistake repeated after the rule was added.
- **Private.** Nothing leaves your machine. The index lives in `~/.linefold-insights`. The only exception is `explain`, which
  sends one finding's examples to the CLI you already use, and says so before it does.

The page is one self-contained HTML file (`~/.linefold-insights/report.html`) built from Linefold's design system: its tokens,
icons and the Inter typeface ([OFL](ui/LICENSE-Inter.txt)). `node ui/gen.mjs <linear-re>` refreshes them.

Design and decisions: [docs/design.md](docs/design.md). Vocabulary: [CONTEXT.md](CONTEXT.md).

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
