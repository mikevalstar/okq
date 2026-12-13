---
type: readme
title: okq documentation
description: How this repo's documentation-first, OKF-shaped docs tree is organised, and the frontmatter and conventions every doc follows.
generated: { by: process:codex, at: 2026-12-13T12:01:25Z }
---

# Documentation

This project is **documentation-first**: decisions, features, and workflows are written here before (or alongside) the code that implements them.

It is also, deliberately, **dogfooding**. `okq` is a query and navigation tool for [Open Knowledge Format](https://github.com/open-knowledge-format/open-knowledge-format) (OKF) bundles — collections of Markdown files with YAML frontmatter, cross-linked into a knowledge graph. This `docs/` tree is intentionally OKF-*shaped*: one concept per file, frontmatter on every doc, cross-links between them. That means `okq` is run against its own documentation as a real test corpus ([ADR-0005](adrs/0005-dogfood-okq-for-docs.md)). We eat our own dog food.

Use the [migration assistant](features/migrate.md) to preview an upgrade. See [OKF 0.3 compatibility](features/okf-03.md) for the new consumer rules and legacy behavior.

## Structure

| Folder | What goes here | When to write one |
|--------|----------------|-------------------|
| [adrs/](adrs/) | Architecture Decision Records — why we chose X over Y | Any time we pick a technology, library, pattern, or approach that would be expensive to reverse (Rust, the `okf` crate, the search backend, edge-type taxonomy…) |
| [features/](features/) | Feature specs — what a command/capability does, its scope, and its acceptance criteria | Before building a new user-visible command (`search`, `neighbors`, `init`…) |
| [workflows/](workflows/) | End-to-end flows `okq` supports, from the point of view of a human *or* an agent (e.g. "explore a bundle: search → neighbors → get") | When defining or changing how a user or agent accomplishes a goal |
| [guides/](guides/) | Developer guides — how to work on this repo, how the libraries we depend on behave, conventions, gotchas | When you learn something a future developer (or AI agent) will need |

Each folder contains a `_template.md` showing the expected format for that doc type. Copy it as the starting point for new docs.

## Frontmatter

Every doc starts with YAML frontmatter so docs can be searched, filtered, and graph-traversed programmatically — by `okq` itself, by other OKF tooling, and by agents:

```yaml
---
type: adr            # Required for inclusion in queries — adr | feature | guide | workflow | …
title: Short human-readable title
status: draft        # draft | accepted | active | superseded | deprecated
created: 2026-06-26  # ISO date
updated: 2026-06-26  # ISO date, bump when meaningfully edited
tags: [cli, graph]   # lowercase, kebab-case
description: One sentence on what this doc covers.
generated: { by: human:mikevalstar, at: 2026-06-26T00:00:00Z }  # who wrote it, when it last meaningfully changed
related: []          # paths to related docs — these become typed graph edges
---
```

OKF 0.3 treats Markdown without a non-empty `type` as a non-concept. It stays valid in the bundle but is excluded from queries. Other keys include standard fields and repository extensions. Doc types add fields on top (ADRs have `supersedes`/`superseded-by`, features have `milestone`, etc.) — see each `_template.md`. The reserved `index.md` (directory listing; the root carries `okf_version`) and `log.md` are **not** concepts and carry no `type`.

The frontmatter here is kept compatible with [OKF v0.3](https://github.com/open-knowledge-format/open-knowledge-format) so this tree stays a valid query target. Where OKF and this repo's needs diverge, the divergence is itself an ADR. The one divergence today is `status`: ours tracks the decision process, not OKF's draft/stable/deprecated lifecycle ([ADR-0017](adrs/0017-keep-process-status-values.md)), so `okq validate` warns on it by design.

## Conventions

- **ADRs are numbered**: `0001-documentation-first.md`, `0002-…`. Numbers are never reused.
- **Other docs are kebab-case**: `explore-a-bundle.md`.
- **One concept per file** — the OKF rule, and what makes the graph queries meaningful.
- **Cross-link liberally.** Use relative paths (`../adrs/0001-….md`) and the `related:` frontmatter field. Links are the edges `okq neighbors`/`backlinks`/`path` traverse; an unlinked doc is an orphan.
- **Decisions become immutable at commit, not at `accepted`.** While a doc is still uncommitted (being drafted in the working tree), edit it freely — even an `accepted` one. Once it's committed, history exists and others may rely on it: don't rewrite it — write a new ADR that supersedes it and flip the old one's `status` to `superseded` (and set `superseded-by`).
- **Statuses flow forward**: `draft` → `accepted`/`active` → `superseded`/`deprecated`.

## See also

- [design overview](guides/design-overview.md) — the durable design picture: vision, principles, architecture, and where everything is tracked now.
- [CHANGELOG.md](../CHANGELOG.md) — release history.
- [OKF specification](https://github.com/open-knowledge-format/open-knowledge-format) — the canonical format this project targets and this docs tree conforms to.
