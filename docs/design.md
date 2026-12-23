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
| 5 | Output | A terminal report; `--open` writes one self-contained HTML page and opens it: the findings, worst first (decision 13). | Instant, nothing to install. The page is the file: it can be opened offline or sent to someone as is. |
| 6 | Closing the loop | `apply <id> "rule"` appends to `./AGENTS.md` and makes sure `./CLAUDE.md` imports it (`@AGENTS.md`). Applied again for the same finding, it replaces the rule's line and counts repeats from then. | AGENTS.md is read by Codex, Cursor, and others. The import line covers Claude Code. |
| 7 | Recurrence | Each rule remembers its signature and the time it was added. The report shows "N repeats since". | This is the outcome the product sells. Neither competitor shows it. |
| 8 | Privacy | By default nothing leaves the machine: no network, no telemetry. `explain` sends at most 3 error samples to the user's own `claude` or `codex` CLI, and says so before it does. | Trust is the barrier to adoption for a tool that reads every session. Every claim here has to be literally true. |
| 9 | Name and place | `~/Documents/linefold-insights`, its own repository, MIT OR Apache-2.0 (the same as sedimentdb). Crate and binary are both `linefold-insights`. | Open source, kept separate from the core product's private repository. |
| 10 | What counts as a finding | A signature seen in **2 or more sessions** in the window (30 days by default). Rejections ("the user doesn't want to proceed") and bare exit codes with no message don't count. | "Repeated" means across sessions, not retries inside one session. |
| 11 | The bridge to Linefold | One footer line pointing to a team workspace. | **Open, and the user's call:** the invite flow from the earlier verdict (teammate's report merged into a workspace) isn't built. |
| 12 | `npx` | **`@linefold/insights`**: a JS launcher whose optional dependencies are `@linefold/insights-<platform>-<arch>`, prebuilt binaries for darwin-arm64/x64, linux-x64/arm64 (musl) and win32-x64. Built and published by the manual `release` workflow. | One Rust codebase, the same speed, and `npx` works. Not a TypeScript port (two parsers, slower) or WASM (single-threaded). |

| 13 | The page's layout (first decided 2026-12-20; redesigned 2026-12-23) | **Start here**: one 760px column. The heading says how many mistakes repeated this week, the worst group is open with one button (**Copy prompt for all N**), and the other groups are folded lines that still say when a rule didn't hold or a mistake is new. A mistake opens in place: an example, one sentence, **Copy rule prompt**; the chart, projects, agents, other examples and the `apply` command sit behind **More details**. Views: This week, Quiet, Rule added. One Filter menu: error text, project, agent, group by. Checkboxes in the left margin, with shift-click ranges and ⌘A, bring up a bar (one prompt, or **Copy as Markdown**). Icons only where they help you find something faster or say what a click does: priority on the group title, never on rows; under More details, status, agents and projects are pills with their icons. Light or dark follows the system until someone switches it at the top. The view and that choice are remembered in localStorage. | It is the only layout whose first screen answers "what do I fix first?", and it stays short with 173 findings. **Rejected:** the team issues list it replaces (64 icons on the first screen, everything at once); a flat quiet list (no place to start); a reading pane (two things to read at all times, no room on a phone); and earlier, a card grid, a stack of one card at a time and a runs sidebar. **Dropped with the issues list:** Copy explain command, ordering, choice of columns, the All tab, the status, priority and last-seen filters, a group's select-all, the Linefold-for-teams line. |
| 14 | Priority and status | **Priority** from the share of the window's sessions a finding broke: urgent ≥ 1 % (and ≥ 5 sessions), high ≥ 0.3 % (≥ 3), medium ≥ 0.1 % (≥ 3), else low; one lower if not seen this week. **Status**: New (first seen on this machine this week), Repeating (seen this week, or its rule did not hold), Quiet (not this week), Rule added (no repeats since). Both are computed by Rust and tested. | Deterministic and explainable in one line ("Urgent: in 290 of 3,127 sessions, 9.3 %"). On the measured machine: 5 urgent, 14 high, 30 medium, 124 low. A share, not a count, so a light user's two sessions are never urgent. ponytail: thresholds are guesses; tune them with real users. |
| 15 | How the page is built | **Plain JavaScript and CSS, no framework, no build step.** Rust embeds the data as JSON; `ui/app.js` draws the list; `ui/app.css` styles it on linear-re's tokens; `ui/gen.mjs` pulls the tokens and icons. All of it is compiled into the binary (`include_str!`). | A few hundred rows re-render in about a millisecond, so React buys nothing here and would add a toolchain to a Rust repository. `cargo build` stays the only build. Upgrade path: window the list if a report passes a few thousand rows. |

## Deliberately not built yet

- Cursor, Copilot, and Gemini sources.
- A shareable image card. Copy as Markdown covers sharing a selection for now.
- Saved runs, to compare two reports. New, Repeating and Quiet come from the timestamps instead.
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
src/html.rs    the page: priority, status, per-day activity → JSON, inlined with the UI below
ui/app.js      the page (groups, open mistake, filter, selection, copy)
ui/app.css     its styles, on linear-re's tokens
ui/gen.mjs     pulls tokens.css and icons.js from linear-re
```
