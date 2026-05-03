# declarator - Pre-edit Intent Declaration Sentinel

## What is declarator

`sentinels` family の declaration 層。AI エージェントに編集前に「どの種類の編集か」を MCP tool 経由で宣言させ、single-use ticket と PreToolUse hook で native Edit/Write/MultiEdit を gate する。

meta-edit (https://github.com/hiniachi/meta-edit) の declaration + ticket binding パターンを Rust で再実装。

## Status

Phase 0 (skeleton)。Phase 1 実装は Issue 参照。

## Architecture

```
[agent intent]
  -> mcp__declarator__declare_<kind>      (MCP tool, issues ticket)
  -> .declarator/state/grants/<token>.json (project-scoped ticket store)
  -> native Edit/Write/MultiEdit
  -> PreToolUse hook                       (matches target_file, consumes)
  -> .declarator/state/edits.jsonl         (append-only audit log)
```

## Design Decisions

| Decision         | Choice                              | Rationale                                          |
| ---------------- | ----------------------------------- | -------------------------------------------------- |
| Storage scope    | project (`.declarator/state/`)      | subagent state sharing without cross-project leak  |
| Token format     | single-use, file-based              | meta-edit と同じ。HMAC は Hanlon前提でスコープ外   |
| Implementation   | Rust (default)                      | sentinels family と一貫(Phase 1 Issue で確定)      |
| Starting kinds   | refactor_only, boundary_condition, docs_only | Phase 0 baseline 後に拡張判断              |
| MCP transport    | stdio                               | Claude Code 標準                                   |

## Phase 1 Acceptance Criteria

Issue 参照(repo の最初の Issue)。要約:

- MCP stdio server: initialize / tools/list / tools/call 動作
- declare_<kind> tool: ticket 発行 + ファイル書き込み
- PreToolUse hook: ticket 照合・consume・edit log 追記
- CLI: `declarator serve | log | install-hooks`
- spike (`/tmp/declarator-spike/`) の 4 シナリオ全部 pass

## Open Questions (resolved in Phase 1 Issue)

| # | 質問                                                          |
| - | ------------------------------------------------------------- |
| 1 | 実装言語: Rust vs Node                                        |
| 2 | subagent fan-out: parent declare → child Edit の動作          |
| 3 | subagent allowed-tools restriction での MCP tool 可視性       |
| 4 | concurrent same-target subagents の race 対応                 |
| 5 | ticket TTL の設定                                             |

## Out of Scope (Phase 2 deferred)

- gates 拡張: kind-bound test selection (G2)
- chronicler 拡張: kind metadata in edit detection (G3)
- bash-write-bypass hook (shields でカバー、別途 gap analysis)
- 4-18th kinds (Phase 0 baseline 後)

## References

- ADR-0061: https://github.com/thkt/dotclaude/blob/main/docs/decisions/0061-adopt-meta-edit-declaration-pattern-as-a-new-sentinel.md
- meta-edit upstream: https://github.com/hiniachi/meta-edit
- meta-edit SPEC (Article 5 binding principles): https://github.com/hiniachi/meta-edit/blob/main/docs/SPEC.md
- spike: `/tmp/declarator-spike/` (Node + Bash, 110 LOC, 4/4 lifecycle test pass)

## Commands (after Phase 1 implementation)

```bash
declarator serve              # MCP stdio server
declarator log [--kind NAME]  # Print edits.jsonl entries
declarator install-hooks --scope user|project
```
