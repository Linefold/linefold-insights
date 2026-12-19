# linefold-insights

The open-source CLI that finds the mistakes a developer's coding agents keep repeating, and stops them.

## Language

**Session**:
One conversation with a coding agent, as the agent stores it on disk: one file.
_Avoid_: chat, transcript, run

**Source**:
The coding agent that wrote a session (Claude Code, Codex).
_Avoid_: tool, provider, harness

**Occurrence**:
One failed tool call inside a session, with its error text and time.
_Avoid_: error event, failure

**Signature**:
An occurrence's error text with the parts that vary (paths, numbers, ids) masked, so the same mistake matches across sessions and sources.

**Finding**:
A signature with occurrences in two or more sessions in the window. It's what the report lists.
_Avoid_: insight (in Linefold, an Insights report is the app's model-written report), issue, pattern

**Priority**:
How much a finding hurts, from the share of the window's sessions it broke: Urgent, High, Medium or Low, one lower when it has not happened this week.

**Status**:
Where a finding stands: **New** (first seen on this machine this week), **Repeating** (seen this week, or back after its rule), **Quiet** (not seen this week), **Rule added** (no repeats since its rule).
_Avoid_: state, stage

**Rule**:
A line of guidance written into the project's AGENTS.md to stop a finding. It remembers its signature and when it was added.
_Avoid_: guidance (the Linefold app's word for the team-wide version, **Agent guidance**)

**Repeat**:
An occurrence of a rule's signature after the rule was added. "0 repeats since" is the outcome the product sells.

## Relationships

- A **Session** has one **Source** and zero or more **Occurrences**.
- **Occurrences** with the same **Signature** in two or more **Sessions** make a **Finding**.
- A **Rule** is added for one **Finding**. Its **Repeats** are counted from then on, and decide whether the finding's **Status** is Rule added or Repeating.
- In the Linefold app, a **Rule** shared with a team becomes **Agent guidance**.
