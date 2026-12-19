# linefold-insights: design

The open-source CLI that brings developers to Linefold. One command reads the coding-agent sessions already on your machine and
tells you which mistakes your agents keep repeating, across tools. One more command writes the fix into the instructions every
agent reads, and later runs show whether it stayed fixed.

The one idea: **a mistake your agent makes once, no agent makes again.** The CLI proves this for one person. Linefold delivers it to a team.

## Facts measured on 2026-12-19 (one heavy user's machine)

- Claude Code: 3,137 session files, 7.7 GB in `~/.claude/projects/**/*.jsonl`, of which 6.5 GB is from the last 30 days.
  Reading 6.5 GB with a warm cache takes 0.6 s. A failed tool call is a line with `"is_error":true`, and its text is in a
  `tool_result` block. There were 2,903 failed calls in 30 days.
- Codex: 91 files, 61 MB in `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`. A failed command is a `function_call_output`
  whose output contains `Process exited with code N` with N ≠ 0.
- Cursor: 39 chats as SQLite `store.db` under `~/.cursor/chats/<hash>/<id>/`.
- Clustering errors by normalized text, with no LLM involved, already reproduces the in-app report's insights. Two examples:
  `cd: no such file or directory: app` (20+ times a week) and the review word-limit error (46 times a week).
- The single-player version already exists: Claude Code's `/insights` and Code Insights (MIT, 80 stars). Neither writes the
  rule back for you, and neither tracks whether a mistake recurs. Those two gaps are this product.

## Decisions (grilling round, recommendations taken)

| # | Question | Decision | Why |
|---|---|---|---|
| 1 | What does "under a second" mean? | **Warm runs** take < 1 s end to end. The first run on a machine is an import, and it says how long it took. | A cold parse of 6.5 GB can't be sub-second in any language. An incremental index makes every later run read only the bytes added since. |
| 2 | Language | **Rust**, one static binary. | At 6.5 GB a month, parsing is the bottleneck. (An earlier estimate of "a few hundred MB" was wrong.) |
| 3 | Where do findings come from? | **Error clustering, with no LLM**: failed tool calls, normalized into a signature and grouped. An LLM is used only by `explain`, to draft a rule's wording. | Keeps the main path instant, free, and private. The LLM writes words. It doesn't detect anything. |
| 4 | Sources in v1 | Claude Code and Codex. Cursor comes next. | Both are append-only JSONL files. Cursor needs a SQLite reader and its schema is undocumented. |
| 5 | Output | A terminal report; `--open` writes the same report as one self-contained HTML page (Linefold's report page: tokens, icons and Inter inlined, dark and light by the system's setting) and opens it. | Instant, nothing to open. An HTML or shareable card waits until the findings prove good enough to act on. |
| 6 | Closing the loop | `apply <id> "rule"` appends to `./AGENTS.md` and makes sure `./CLAUDE.md` imports it (`@AGENTS.md`). | AGENTS.md is read by Codex, Cursor, and others. The import line covers Claude Code. |
| 7 | Recurrence | Each rule remembers its signature and the time it was added. The report shows "N repeats since". | This is the outcome the product sells. Neither competitor shows it. |
| 8 | Privacy | By default nothing leaves the machine: no network, no telemetry. `explain` sends at most 3 error samples to the user's own `claude` or `codex` CLI, and says so before it does. | Trust is the barrier to adoption for a tool that reads every session. Every claim here has to be literally true. |
| 9 | Name and place | `~/Documents/linefold-insights`, its own repository, MIT OR Apache-2.0 (the same as sedimentdb). Crate and binary are both `linefold-insights`. | Open source, kept separate from the core product's private repository. |
| 10 | What counts as a finding | A signature seen in **2 or more sessions** in the window (30 days by default). Rejections ("the user doesn't want to proceed") and bare exit codes with no message don't count. | "Repeated" means across sessions, not retries inside one session. |
| 11 | The bridge to Linefold | One footer line pointing to a team workspace. | **Open, and the user's call:** the invite flow from the earlier verdict (teammate's report merged into a workspace) isn't built. |
| 12 | `npx` | **`@linefold/insights`**: a JS launcher whose optional dependencies are `@linefold/insights-<platform>-<arch>`, prebuilt binaries for darwin-arm64/x64, linux-x64/arm64 (musl) and win32-x64. Built and published by the manual `release` workflow. | One Rust codebase, the same speed, and `npx` works. Not a TypeScript port (two parsers, slower) or WASM (single-threaded). |

## Deliberately not built yet

- Cursor, Copilot, and Gemini sources.
- A shareable image card (the page's At a glance has a Copy summary for now).
- The teammate invite and merge into a Linefold workspace (decision 11).
- Semantic clustering (for example, two differently worded errors that are the same mistake). Normalization is lexical: paths,
  numbers, and ids get masked. Upgrade path: embeddings, or an LLM merge pass inside `explain`.
- Mistakes that aren't errors, such as the user correcting the agent ("no, use pnpm"). Those need a model to read the
  transcript, which is what the Linefold app's Insights run does.

## Layout

```
src/main.rs    commands: report (default), explain, apply
src/scan.rs    finding session files, parsing new bytes, error signatures
src/store.rs   the incremental index and rules (~/.linefold-insights/)
```
