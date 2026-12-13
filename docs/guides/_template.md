---
type: guide
title: Guide name
description: Template for a developer guide. Copy it to start a new one.
status: active # draft | active | deprecated
created: 2026-06-26
updated: 2026-12-13
tags: []
generated: { by: process:codex, at: 2026-12-13T12:01:25Z }   # when copying: you (or an agent, e.g. okq/0.10.0) and now
# Trust & lifecycle (OKF v0.3, §5.2–§5.5) — all optional; absence means
# `status: stable`, trust tier `unverified`, no review deadline. Fill `verified` in when
# someone confirms the current text. Keep older reviews as history.
# verified: [{ by: human:<reviewer>, at: <YYYY-MM-DD> }]
# stale_after: <YYYY-MM-DD>   # when the next review is due (midnight UTC)
audience: dev # dev | agent | both — who this guide is written for
related: [] # paths to related docs
---

# Guide name

## Purpose

What this guide helps a developer of this repo (or an agent working in it) do, in one or two sentences.

## Background

Any context needed to follow the guide — what the library/tool/spec is, why we use it, links to official docs (the [OKF spec](https://github.com/open-knowledge-format/open-knowledge-format), the [`okf` crate](https://crates.io/crates/okf), etc.).

## The guide

The actual content: how-to steps, conventions, API patterns, gotchas. Prefer concrete examples (real commands, real Rust snippets) over abstract description.

```sh
# real, runnable examples beat prose
```

## Gotchas

Surprising behaviors, sharp edges, things that cost someone an afternoon (mise-shim PATH issues, frontmatter quoting, OKF-vs-repo conformance gaps). This section is often the most valuable part — keep it updated.

## References

- Official docs, source links, related guides and ADRs.
