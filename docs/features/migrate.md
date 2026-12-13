---
type: feature
title: okq migrate — assisted migration to OKF 0.3
description: Preview mechanical edits and hand unresolved decisions to an agent or author.
status: active
tags: [migration, okf, agents]
generated: { by: process:codex, at: 2026-12-13T12:01:25Z }
---

# okq migrate

See [OKF 0.3 compatibility](okf-03.md), [validation](validate.md) and
[the CLI schema](schema.md).

## Contract

For older and unversioned bundles, give one short stderr hint on bundle reads.
Keep stdout pipe-safe. Do not warn for a 0.3 bundle or bundle-independent commands.
Set `OKQ_NO_VERSION_WARNING=1` to suppress the hint.

`okq migrate` and `--dry-run` only preview. `--json` provides a stable handoff
with relative paths, lines, field names, changes and instructions. `--check`
returns 3 while migration is outstanding. `--to 0.3` is the only supported target.

- `--write` anchors paths only when OKF's legacy root fallback resolves them.
  Reparse each change, preserving unrelated YAML, comments and Markdown.
- Report untyped files, old timestamps, citation sections, lost review coverage
  and malformed metadata. Never infer a type, actor, date or verification.
- Change the root declaration last. Defer it on blocking findings. An author
  can explicitly retain intentional non-concepts with `--allow-untyped`.
- Respect ignore rules, refuse unsafe writes, and never downgrade a newer bundle.
  Run `okq migrate --check`, `okq validate --check` and `okq deadlinks --check`
  afterwards. A second write should make no changes.
