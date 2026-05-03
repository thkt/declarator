# declarator

Pre-edit intent declaration sentinel for Claude Code. Forces the agent to declare the kind of edit (e.g. `refactor_only`) before native `Edit` / `Write` / `MultiEdit` runs, and binds the declaration to a single-use ticket validated by a PreToolUse hook.

Status: Phase 0 (skeleton). Implementation tracked in the Phase 1 Issue.

## Architecture

```text
[agent intent]
    -> mcp__declarator__declare_<kind>   (issues ticket -> .declarator/state/grants/<token>.json)
    -> native Edit/Write/MultiEdit
    -> PreToolUse hook                    (matches target_file, consumes ticket -> .declarator/state/edits.jsonl)
    -> edit lands
```

## Position in the sentinels family

| Sentinel    | Phase                      | Role                                       |
| ----------- | -------------------------- | ------------------------------------------ |
| shields     | PreToolUse Bash + Perm     | Command guard, file ACL                    |
| guardrails  | PreToolUse Edit            | Lint with severity-based block/warn        |
| formatter   | PostToolUse Edit           | Silent format                              |
| reviews     | PreToolUse Skill           | knip / lint / tsc context inject           |
| gates       | PostToolUse Edit           | Lint, type-check, test                     |
| chronicler  | PostToolUse + Stop         | Documentation lifecycle                    |
| declarator  | Pre-edit declaration       | Force intent declaration, ticket binding   |

declarator is the only sentinel that requires the agent to act *before* attempting an edit.

## References

- [ADR-0061 (parent decision)](https://github.com/thkt/dotclaude/blob/main/docs/decisions/0061-adopt-meta-edit-declaration-pattern-as-a-new-sentinel.md)
- [meta-edit (concept reference)](https://github.com/hiniachi/meta-edit)

## License

MIT
