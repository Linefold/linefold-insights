# Linefold Insights

Find the mistakes your Claude Code and Codex agents keep repeating, and turn each one into a rule they follow.

```sh
npx @linefold/insights
```

Run it where you use Claude Code or Codex. It reads the last 30 days of sessions on that machine and lists the failures that
came back, most frequent first. [linefold.app/insights](https://linefold.app/insights)

## Fix a repeat

```sh
linefold-insights --open                         # the report in your browser: filter, triage, bulk-draft rules
linefold-insights explain 9ab8a0                 # draft a rule with your own claude or codex CLI
linefold-insights apply 9ab8a0 "Check pwd before cd into app/"   # writes it into ./AGENTS.md
linefold-insights --days 90                      # look further back
```

`apply` writes the rule into `AGENTS.md`, which Codex and Cursor read, and imports that file from `CLAUDE.md` for Claude Code.
Later reports count how often the mistake came back after the rule was added. If it keeps coming back, `apply` a better rule: it
replaces the first one.

`linefold-insights` is on your PATH after `npm i -g @linefold/insights`. Before that, prefix commands with `npx @linefold/insights`.

## Why trust it

- **Nothing leaves your machine.** No network, no telemetry. The only exception is `explain`, which sends one finding's
  examples to the `claude` or `codex` CLI you already use, and tells you before it does.
- **No model in the loop.** Failed tool calls are grouped by their error text, with paths, numbers and ids masked.
- **Fast.** The first run read 7.7 GB of sessions in 0.9 s on an M3 Pro. Later runs read only what's new (0.09 s).

It reads `~/.claude/projects` and `~/.codex/sessions` and keeps its index in `~/.linefold-insights`. It runs on macOS and Linux
(arm64 and x64) and Windows (x64), with Node 18 or newer.

Free and open source, under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The report's typeface is
Inter, under the [OFL](ui/LICENSE-Inter.txt). Working on it: [CONTRIBUTING.md](CONTRIBUTING.md), [docs/design.md](docs/design.md),
[CONTEXT.md](CONTEXT.md).
