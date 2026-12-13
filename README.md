# okq

A fast, local command-line tool for searching and navigating [Open Knowledge Format](https://github.com/open-knowledge-format/open-knowledge-format) (OKF) bundles: directories of Markdown files with YAML frontmatter, cross-linked into a knowledge graph.

> Beta. Every command is implemented and tested. The `--json` shapes and exit codes are stable enough to script against. See the [design overview](docs/guides/design-overview.md) for how it's shaped and the [CHANGELOG](CHANGELOG.md) for releases.

okq runs full-text search, frontmatter queries, and graph navigation over a tree of docs. It is deterministic and local: no embeddings, no network, no API key, same answer every time. The same command works whether a person runs it or a program does, because every command has a `--json` mode and documented exit codes.

## What's an OKF bundle?

OKF is a small, vendor-neutral convention: one concept per Markdown file, a handful of well-known YAML frontmatter keys (`type`, `title`, `tags`, …), and links between files. ADRs, design docs, runbooks, and wikis all fit it. okq works on any OKF bundle, and degrades gracefully on any Markdown-with-frontmatter tree.

## Install

```sh
cargo install okq
```

Or with [mise](https://mise.jdx.dev), either from the [aqua registry](https://github.com/aquaproj/aqua-registry)
(prebuilt, checksum-verified — needs mise 2026.8.6 or newer), straight from the
GitHub release, or compiled from crates.io:

```sh
mise use -g aqua:mikevalstar/okq     # prebuilt, checksum-verified
mise use -g github:mikevalstar/okq   # prebuilt binary
mise use -g cargo:okq                # compile via cargo
```

[aqua](https://aquaproj.github.io) itself works too:

```sh
aqua g -i mikevalstar/okq
```

Prebuilt binaries for macOS, Linux, and Windows are also attached to each
[GitHub release](https://github.com/mikevalstar/okq/releases/latest).

## Usage

Point okq at a bundle with `--bundle` (default: the current directory).

```sh
# full-text search, ranked by relevance
okq search "retrieval latency"

# filter by frontmatter
okq find --type adr --tag security

# read one concept, or a single section of it
okq get adrs/0002-library-stack --section Decision

# read one frontmatter field's value
okq get adrs/0002-library-stack --field status

# follow the links
okq neighbors adrs/0002-library-stack
okq backlinks features/search
okq path features/search features/get

# health and overview
okq deadlinks
okq orphans
okq stats
okq validate          # OKF conformance report (alias: okq doctor)
okq lint              # authoring hygiene: orphans, empty sections, heading drift

# trust: what's still in progress, and what a human signed off on
okq find --status draft
okq find --trust human-reviewed
```

You don't need the full path. A unique suffix is enough: `okq get 0002-library-stack`.

## Scripting and agents

Every command takes `--json` and writes one JSON document to stdout; messages and progress go to stderr. Exit codes are documented (below), so a script can branch on `$?` without parsing output. That makes okq a clean tool call for an LLM assembling context: it returns the relevant locations instead of dumping whole files.

```sh
okq search auth --json | jq -r '.results[].path'
okq find --tag security --json | jq '.count'
okq deadlinks --check        # exit 3 if any dead links, for CI
```

`okq schema <command>` prints the JSON Schema for that command's output, generated from the code, so you can validate against it.

## Agent skills

okq ships [Agent Skills](https://agentskills.io) that teach an AI agent to use okq well — so adopting okq also onboards the agents that work in your bundles. They follow the open `SKILL.md` standard and work in Claude Code and other compatible agents.

| Skill | What it does |
|-------|--------------|
| `okq-explore` | Search and navigate a bundle to assemble context before work. |
| `okq-write-okf` | Author OKF docs from okq's templates, with cross-links and verification. |
| `okq-maintain` | Find and fix bundle rot; audit a doc against the code. |
| `okq-reference` | The okq CLI contract — loaded automatically as background knowledge. |

Install them with okq itself:

```sh
okq skills install            # into this project (.agents + .claude)
okq skills install --global   # into ~/.agents + ~/.claude, for every project
```

This writes the skills to a canonical `.agents/skills/` and symlinks them into `.claude/skills/` (the same layout [skills.sh](https://www.skills.sh) uses). The skills are embedded in the binary, so this works offline; re-run any time to update. Prefer the registry, or want the latest between okq releases?

```sh
okq skills install --via-skills-sh   # delegates to: npx skills add mikevalstar/okq
okq skills install --from-repo       # fetch the latest from GitHub (the one networked command)
```

Then invoke one with `/okq-explore`, `/okq-write-okf`, or `/okq-maintain`; `okq-reference` loads on its own when okq or OKF comes up. Run `okq skills list` to see what's bundled.

**These are complete, working skills — but treat them as a starting point.** You'll get the most out of them by tailoring each `SKILL.md` to your own documentation setup: your bundle layout, your frontmatter keys and status lifecycle, the conventions your team already follows. The defaults are sensible; your edits make them sharp.

**A note on scale.** Skills like these earn their keep on **large bundles — roughly 100+ documents** — where an agent genuinely needs ranked search and graph navigation to find the right context without reading everything. On a small bundle, an agent is just as effective reading and grepping the files directly, and the skills add little. Reach for them when the docs have outgrown what fits comfortably in a single look.

## Commands

| Command | What it does |
|---------|--------------|
| `okq search <query>` | Ranked full-text search over section text (BM25). |
| `okq find` | Filter concepts by `--tag`, `--type`, `--where field=value`, `--match` (`--regex`), `--status`, `--trust`, `--stale`. |
| `okq get <concept>` | Print a concept's frontmatter and/or body, or one `--section` or `--field`. |
| `okq neighbors <concept>` | Adjacent concepts via the link graph (`--depth`, `--direction`, `--edge`). |
| `okq backlinks <concept>` | Concepts that link to this one. |
| `okq path <a> <b>` | Shortest link path between two concepts (`--undirected`). |
| `okq orphans` | Concepts with no inbound links (`--check` for CI). |
| `okq deadlinks` | Broken links pointing at missing concepts (`--check` for CI; `--phantoms` also lists bare `[[wikilinks]]` to not-yet-created notes). |
| `okq stats` | Counts by type, tag, trust tier and status; link density, edge types, hubs. |
| `okq validate` | Check OKF conformance; report unparseable/untyped/malformed docs, dead links, and staleness (alias `doctor`, `--check` for CI, `--today` for reproducible staleness). |
| `okq lint` | Authoring hygiene beyond conformance: 13 coded rules (`--rule`/`--ignore`, `--check` for CI). Never affects conformance. |
| `okq schema [<cmd>]` | JSON Schema for a command's `--json` output. |
| `okq migrate` | Preview an OKF 0.3 migration, apply safe edits with `--write`, or get file-by-file agent instructions with `--json`. |
| `okq spec` | Print the OKF specification this build implements (v0.3 by default, `--okf-version 0.2` for the previous edition; `--section` for one heading). |
| `okq init` | Scaffold a new bundle: `adrs/` + `features/`, a seed ADR, a README. |
| `okq new <type> [title]` | Add one concept from a template (`adr` numbers itself, `feature` slugifies). |
| `okq index` | Regenerate the `index.md` directory listings (`--check` for CI). |
| `okq skills install` | Install/update the okq-* agent skills (`--global`, `--from-repo`, `--via-skills-sh`). |

Run `okq <command> --help` for flags and examples.

## Starting a bundle

```sh
okq init                       # scaffold an OKF bundle in the current directory
okq new adr "Adopt Tantivy"    # add a numbered ADR from a template
okq index                      # refresh the index.md directory listings
```

`init` is non-destructive: it creates only the files that are missing, and adds its section to an existing README between markers rather than overwriting it. `index` is the maintenance counterpart — re-run it after adding docs to keep each directory's `index.md` listing current; it rewrites only a fenced block, leaving your prose intact.

## Migrating a bundle to OKF 0.3

Older and unversioned bundles get a short warning on stderr. Set
`OKQ_NO_VERSION_WARNING=1` to silence it, for example when querying a plain
Markdown vault. The warning leaves stdout and exit codes unchanged.

```sh
okq --bundle docs migrate                 # preview only
okq --bundle docs migrate --json          # hand off to an agent
okq --bundle docs migrate --write         # apply safe changes
okq --bundle docs migrate --check         # exit 3 until on 0.3
```

The assistant anchors paths that depend on legacy root resolution. It checks
the parsed result before replacing a file. Each file is replaced individually,
so a partial migration can be reviewed and resumed. Keep your changes under
version control. The version marker in the root `index.md` is written last.

For an agent, use this prompt with the bundle path:

> Run `okq migrate --json` on this bundle. Read the files named in manual tasks.
> Preserve existing sources, extension keys and historical reviews. Ask me if
> the evidence does not establish an author, date or intended document type.
> Use `--write` for planned changes. Review the diff, rerun the preview and
> report any remaining decisions. Finish with `migrate --check`,
> `validate --check` and `deadlinks --check` on the same bundle.

Untyped Markdown disappears from 0.3 queries. Use `--allow-untyped` only if
all remaining untyped files should be excluded. The assistant respects
`.okqignore`. Use `--no-ignore` to include the full tree. See
[the migration contract](docs/features/migrate.md) and `okq schema migrate`.

## Ignoring files

Not every Markdown file in the tree is a concept. Drop a `.okqignore` file in the bundle (full `.gitignore` syntax — comments, `!` negation, anchoring, `**`, and per-directory nesting) and matching files drop out of every command:

```gitignore
# fixtures and scratch notes aren't real concepts
tests/
drafts/
!drafts/keep.md
```

Ignored files are treated as if they weren't in the bundle: they don't show up in `search`, `find`, `stats`, or `orphans`; `get` on one reports "not found"; and a link pointing at one becomes a dead link. Pass `--no-ignore` on any command to query the full tree.

## How it works

- Search uses a BM25 index (Tantivy), cached per-bundle under your XDG cache directory and rebuilt when files change. okq never writes into the bundle itself.
- New bundles use [OKF 0.3](docs/features/okf-03.md). A Markdown file needs a `type` to appear in 0.3 queries. Older and unversioned vaults retain plain Markdown support. When a new index would hide notes or break legacy paths, okq leaves the vault unversioned.
- Only complete verifications at or after the last meaningful change count toward trust. `get` preserves review history. `find --stale` includes malformed deadlines (`stale_after_malformed: true`). Use `--today YYYY-MM-DD` to evaluate at midnight UTC.
- Follow source links with `okq neighbors <id> --direction out --edge 'sources[].resource'`. Use `--edge superseded_by` to locate a replacement. Other OKF edges are `resource`, `computation`, `executor.resource`, and `attester.resource`.
- The graph is built from inline Markdown links, from frontmatter relations (`related`, `supersedes`, `depends-on`, …), and from Obsidian-style `[[wikilinks]]` / `![[embeds]]` in the body (edge type `wikilink`; bare names resolve by filename, case-insensitively). Filter to any of them with `--edge`.
- Results are locations, not document dumps: ranked `path:line` plus a short snippet. You expand what you want with `get`.
- Frontmatter is optional: a Markdown file with no frontmatter is still a concept, and its `title` falls back to the filename (so plain note folders are searchable and navigable too).
- **Obsidian-friendly.** Frontmatter `aliases:` resolve a note by any of its alternate names (`okq get Hooman`, `[[Hooman]]`) — below filenames, so a real file always wins. Inline `#tags` in the body count as tags alongside frontmatter `tags:`, so `find --tag` and `stats` see a vault's real tag set. And `deadlinks` separates a genuinely **broken** link from a **phantom** — a bare `[[Note]]` to a note you simply haven't written yet — listing only broken ones by default so it isn't thousands of false alarms on a vault.
- Parsing and the data model come from the [`okf-core`](https://crates.io/crates/okf-core) crate (OKF v0.3), which accepts spaces, emoji, and Unicode in file names ([ADR-0013](docs/adrs/0013-back-to-upstream-okf.md)). okq adds the query and navigation layer on top.

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success, including an empty result (a query that found nothing still ran). |
| 1 | Internal error: bad bundle, I/O, or index failure. |
| 2 | Usage error: bad flags, a malformed `--where`, or an invalid query. |
| 3 | A `--check` run found issues (`orphans`/`deadlinks`). |
| 4 | Concept not found. |
| 5 | Section not found or ambiguous. |

## Packaging

okq is in the [aqua registry](https://github.com/aquaproj/aqua-registry/tree/main/pkgs/mikevalstar/okq),
which is where the `aqua:` install above comes from. New releases are picked up
automatically, and every download is checked against the `.sha256` published
alongside it.

## License

[Apache-2.0](LICENSE), matching OKF and the `okf` crate.
