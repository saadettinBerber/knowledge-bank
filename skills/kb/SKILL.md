---
name: kb
description: Query a knowledge bank (Markdown pages linked into a graph, e.g. a project's software concerns) with the kb CLI - list nodes, the top nodes by PageRank, text search, one node, what it depends on and what depends on it. Use when a task needs facts from a bank or the impact of changing a node, and when building or updating a project's software-concerns bank.
---

# kb

Run the commands exactly as written; only these exist.

| Command | Answers |
|---|---|
| `kb <bank> top [count] --json` | The nodes most others depend on (PageRank); 5 by default. A good start. |
| `kb <bank> search "<text>" [count] --json` | Nodes whose title, description or page contains the text; 20 hits by default. Quote the text. |
| `kb <bank> list [count] --json` | Nodes sorted by id; 20 by default. |
| `kb <bank> show <id> [--full] --json` | A node's kind, title, description and parent. Add `--full` to include the entire Markdown page in `markdown`. |
| `kb <bank> depends-on <id> --json` | What the node depends on. |
| `kb <bank> dependents <id> --json` | What depends on the node: what a change to it affects. Direct ones only; repeat for further steps. |
| `kb <bank> children <id> --json` | The nodes under it in the folder tree; for a folder ask its `<folder>/overview`. |
| `kb <bank> missing --json` | Relation targets nobody has written yet. |
| `kb <bank> stale [count] --json` | Nodes citing code that changed in the repository they are read against since the `x-commit` they are checked against (the nearest `type: Subsystem` overview, else `index.md`), then the nodes depending on them, in any subsystem. Run it before trusting a page about code. |
| `kb <bank> render --json` | Regenerates the bank's `html/`; run it after editing pages. The look comes from `x-view` in the bank's `index.md`: `software-concerns` (the default) or `principles`. |

- **Arguments:** `<bank>` is a folder name in `~/.local/share/knowledge-bank/` (`ls` it); `<id>` is a page path in the bank without `.md`, as the other commands print it, and a folder's own node is `<folder>/overview`; `[count]` may be left out.
- **Output:** a list comes as `{"items": [...], "omitted": n}`. Empty `items` means nothing matched; `omitted` above 0 means give a larger count to see the rest. An error goes to stderr as `{"error": {"code", "message", "hint"}}` with exit 1 (failure) or 2 (wrong command).
- After a search, run `kb <bank> show <id> --full --json` to read the original Markdown including YAML front matter. Without `--json`, `--full` prints the file verbatim. An unwritten relation target returns `status: "not written yet"` and has no `markdown` field.
- A successful command can print an update notice to stderr. Parse the answer from stdout and check the exit code. Set `KB_NO_UPDATE_CHECK=1` to skip the hourly GitHub check and suppress update notices.
- **Schemas:** `kb tools <command>` prints one command's full input and output schema, like an MCP tool definition.
- **Writing:** pages are plain md, edited directly. Never edit `html/`.
- **A project's software concerns:** before building or updating such a bank, read `rules.md` of the [clean-software-concerns](https://github.com/saadettinBerber/clean-software-concerns) repo in full; it sits next to the folder the `catalog` bank links to (`readlink -f ~/.local/share/knowledge-bank/catalog`). It sets the tree, the node types, what to leave out and the independent audit; the headings come from the `catalog` bank.
