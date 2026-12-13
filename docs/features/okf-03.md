---
type: feature
title: OKF 0.3 compatibility
status: active
description: Interpret trust, freshness, path fields and version declarations consistently across okq.
tags: [okf, graph, trust]
generated: { by: process:codex, at: 2026-12-13T12:01:25Z }
---

# OKF 0.3 compatibility

This updates [trust](trust.md), the [graph](graph.md), [scaffolding](scaffold.md),
[validation](validate.md) and the [offline specification](okq-spec.md).

## Behavior

- Print 0.3 by default. Keep the previous text under `okq spec --okf-version 0.2`.
- Count complete reviews at or after the last meaningful change. Show older
  events as history. Evaluate freshness at the current instant, or midnight
  UTC for an explicit `--today`. Flag malformed deadlines and include them in
  `find --stale`.
- Graph each local concept referenced through a path field. Use the field
  name for edge filters, with `sources[].resource` for all source entries.
  Files that are assets can resolve successfully without becoming nodes.
- New bundles declare 0.3. Preserve existing declarations. Keep legacy path
  fallbacks and plain Markdown queries for older and unversioned bundles.
  In 0.3, untyped Markdown stays outside the graph and query results.

## Acceptance

Exercise a rewritten concept, timezone boundaries, malformed dates, path edges
in both directions, ignored targets and both embedded versions in CLI tests.
