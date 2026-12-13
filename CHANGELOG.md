# Changelog

All notable changes to okq are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and okq aims to follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). The `--json` shapes
and exit codes are treated as an agent/script contract — breaking either is a
deliberate, documented change.

Releases are cut by pushing a `vX.Y.Z` tag, which publishes to crates.io and
attaches prebuilt binaries to the GitHub Release.

## [Unreleased]

## [0.12.0] — 2026-12-13

### Added

- `okq migrate` previews an OKF 0.3 upgrade. `--json` provides per-file
  instructions for agents, `--write` applies safe changes and `--check`
  reports pending migrations. Manual decisions defer the version change.
- Bundle commands give a one-line stderr hint for older or unversioned
  bundles. Set `OKQ_NO_VERSION_WARNING=1` to silence it.

### Changed

- Migrated the project documentation bundle to OKF 0.3 using `okq migrate`.

## [0.11.0] — 2026-12-13

### Added

- `okq spec` embeds the official OKF 0.3 specification. Select the previous
  text with `okq spec --okf-version 0.2`.
- Graph queries now follow all six OKF path fields, including
  `--edge 'sources[].resource'` and `--edge superseded_by`. Missing local
  paths appear in `deadlinks`. Assets and external resources stay out of the graph.

### Changed

- Only current, complete reviews confer trust, including in older bundles.
  Earlier events remain visible in `get`. Freshness compares absolute instants.
  Malformed deadlines set `stale` and `stale_after_malformed` to true.
- Updated the four bundled agent skills and new bundle templates for OKF 0.3.
  Existing version declarations are preserved. Vaults relying on untyped notes
  or legacy path resolution remain unversioned when creating their first index.
- Updated `okf-core` and `okf-validator` to 0.3.0. In bundles declaring OKF 0.3,
  Markdown files without a `type` are excluded from queries and trigger a
  validation warning. Older and unversioned bundles keep these files queryable
  and continue to fail `validate --check` for a missing `type`.
- Updated Rust dependencies, including `ureq` 3.6.0, which now uses AWS-LC
  for TLS when installing skills from a repository.

## [0.10.0] — 2026-10-31

### Changed

- **`okq deadlinks` now checks link anchors.** A link like `other.md#setup`
  (or `#setup` within the same doc) is reported as broken when the file exists
  but has no matching heading. `okq validate` already warned about these. If a
  bundle has stale anchors, `deadlinks --check` now exits 3 where it used to
  pass. `[[Note#Heading]]` wikilink anchors are not checked.
- **Minimum supported Rust is now 1.90** (was 1.89), so ordered-float can move
  to 5.5.
- **tantivy 0.27.** The search index schema version is bumped, so existing
  caches rebuild once on the next search.

## [0.9.1] — 2026-10-10

### Changed

- **Minimum supported Rust is now 1.89** (was 1.85). The old floor was holding
  back tantivy, ignore, time and uuid, and nothing in CI checked it.
- **Dependencies brought up to date**, including tantivy 0.26, dirs 7, ignore
  0.4.33, clap 4.6.7, ureq 3.4.2 and rustls 0.23.45. The on-disk index format
  is unchanged, so existing search caches keep working.
- **`okq search '/…/'` is now a usage error (exit 2).** tantivy 0.26 reads a
  query wrapped in slashes as a regex, which okq does not enable. Before, it
  was searched as plain text. Slashes inside a query (`a/b`) still work.

## [0.9.0] — 2026-09-05

### Changed

- **Moved to okf 0.2.7, which split into a workspace.** okq now depends on
  [`okf-core`](https://crates.io/crates/okf-core) for the data layer and
  [`okf-validator`](https://crates.io/crates/okf-validator) for `validate` and
  `lint`, rather than the `okf` crate — which is now a CLI binary whose default
  features would add 223 crates of language parsers okq does not use
  ([ADR-0016](https://github.com/mikevalstar/okq/blob/main/docs/adrs/0016-okf-workspace-split.md)).

- **okf rebalanced `validate` and `lint`, and okq follows it.** Most of what
  `okq lint` used to report is an `okq validate` warning now: missing
  `title`/`description`/`generated`, legacy v0.1 `timestamp` and `# Citations`
  blocks, an empty body, a verification predating its `generated.at`, links to
  deprecated concepts, duplicate titles, an out-of-sync `index.md`, and
  staleness. `lint` keeps the authoring-hygiene half and gains rules for
  frontmatter key order, heading hierarchy drift, empty sections, uncited
  sources, non-standard actor identities, untagged `# Computation` blocks, and
  whitespace.

  Expect `okq lint` to get quieter and `okq validate` to get louder. Neither
  changes what counts as *conformant*: every moved rule is a warning, and
  `--check` still gates on errors.

- **Lint rule codes were renumbered — pinned `--rule`/`--ignore` values need
  updating.** The set is now L1–L13. L14, L15 and L16 no longer exist, and L1,
  L9, L10 and L11 mean different things than they did in 0.8. Retired codes are
  a usage error (exit 2) rather than a silent remap onto whatever now holds the
  number, so a stale CI config fails loudly instead of gating on the wrong rule.
  The full before/after table is in
  [docs/features/lint.md](https://github.com/mikevalstar/okq/blob/main/docs/features/lint.md).

- **`--today` moved from `okq lint` to `okq validate`,** following the staleness
  rule it exists for. `okq lint --today` is now a usage error.

- **`okq init` and `okq new` write full timestamps.** `generated.at` is now
  `2026-09-05T14:23:07Z` rather than a bare date, because OKF v0.2 asks for a
  time of day and an explicit UTC offset and okf 0.2.7 warns without them.

### Fixed

- **Bare-date `verified` and `stale_after` keep working.** okf 0.2.7 stopped
  counting a timestamp that carries no UTC offset, which would have silently
  dropped every concept scaffolded by okq 0.3–0.8 to `trust: unverified` and
  made `stale_after: 2026-01-01` never fire. okq now derives the trust tier and
  staleness itself: the tier counts any entry that names a verifier (it answers
  *who* reviewed something, not *when*), and staleness accepts a date or a
  datetime. `okq validate` still reports the imprecise value, so you are told to
  tighten it — the answer just doesn't change underneath you first.

- The release workflow now fills the GitHub Release body from this file's
  section for the tagged version (`taiki-e/create-gh-release-action`'s
  `changelog` input), instead of leaving it empty for hand-written notes.
  One consequence: links in entries should be absolute URLs, not repo-relative
  paths, so they resolve from the Releases page too.

## [0.8.0] — 2026-08-08

### Added

- **`okq spec` — the OKF specification, from the binary.** Prints a
  byte-exact, vendored copy of the upstream OKF v0.2 `SPEC.md`
  ([ADR-0015](docs/adrs/0015-embed-the-okf-spec-text-in-the-binary.md)), so
  the format rules this build implements are available offline, with no bundle
  required. `--section <heading>` narrows to one section (same heading/slug
  matching as `get --section`, misses exit `5`); `--json` emits an
  `okq.spec/v1` envelope with `okf_version`, provenance, and license,
  registered in `okq schema`. The copy is pinned to an upstream commit;
  provenance and the update procedure live in `spec/README.md`.

### Fixed

- **`okq index` stamped a fresh root `index.md` with `okf_version: "0.1"`**
  while `okq init` wrote `"0.2"` — the index-command path now writes `"0.2"`
  too. Swept the remaining OKF v0.1 leftovers while there: stale v0.1 section
  numbers cited in code comments and feature specs (index files are §8,
  conformance §11, versioning §12 in v0.2), and this repo's own
  `docs/index.md` version marker.

## [0.7.1] — 2026-08-02

### Fixed

- **`okq init` now generates the `index.md` listings it seeds.** A freshly
  scaffolded bundle tripped okq's own lint: L16 (index out of sync with its
  directory) and, downstream of it, L15 (the seeded concepts read as orphans
  because nothing linked to them and no index listed them). `init` finishes by
  doing the same work `okq index` does, so a fresh bundle passes
  `okq lint --check --rule L15 --rule L16`.
- `init` reports each path **once**. A seeded `index.md` is written twice — from
  the template, then filled with its listing — and listing it twice read like a
  bug. The strongest verb wins (created > updated > exists).
- The `scaffold` spec said `init` targets OKF **v0.1**; it has targeted v0.2
  since 0.7.0.

### Changed

- `okq new` prints a "run `okq index`" nudge to **stderr**. It deliberately does
  not rewrite the listing itself: stdout stays the created path alone (so
  `$(okq new …)` keeps working), and writing files the caller didn't name is a
  surprise in a scripted context.

## [0.7.0] — 2026-08-02

### Added

- **Trust & lifecycle on every concept** ([trust.md](docs/features/trust.md)).
  Concept records now carry the OKF v0.2 answer to "should I believe this, and
  is it still current": the lifecycle `status`, the **derived** trust tier
  (`unverified` / `machine-confirmed` / `human-reviewed`, computed from the
  `verified` actors — any `human:` verifier wins), and whether the concept is
  past its `stale_after` date.
  - `okq find --status <STATUS>`, `--trust <TIER>` (both repeatable, OR within a
    flag and AND across flags), and `--stale`.
  - `--today <YYYY-MM-DD>` pins the day staleness is evaluated against, so a
    stale query is reproducible; it defaults to the system date.
  - `okq get` prints the `generated` and `verified` events the tier was derived
    from, so the derivation is auditable; `--json` carries them under
    `provenance`.
  - `okq stats` gains trust-tier and status distributions.
  - A producer-defined `status` outside draft/stable/deprecated is reported
    **verbatim**, as §5.4 requires.
- **`okq lint`** ([lint.md](docs/features/lint.md)) — bundle hygiene beyond
  conformance, wrapping okf 0.2's 16 coded rules (L1–L16): orphans no index
  lists, verifications older than the content they cover, links into deprecated
  concepts, stale `index.md` listings, leftover v0.1 `timestamp`/`# Citations`
  blocks, duplicate titles, and more.
  - `--rule` / `--ignore` filter by code (case-insensitively); passing both, or
    an unknown code, is a usage error rather than a silent no-op.
  - `--check` exits **3** when findings survive the filters, joining the shared
    `--check` gate. `--severity` and `--today` work as they do elsewhere.
  - okq lifts okf's `[Lnn] ` message prefix into a structured `rule` field, so
    CI and agents can pin a rule without regexing prose.
  - Lint is an **opinion, not conformance**: it never reports an error severity
    and never changes what `okq validate` calls conformant.

### Documentation

- The four `docs/*/_template.md` templates carry the trust keys as commented
  examples, and two new `docs/tests` fixtures pin the behavior: `trust-shapes.md`
  (a mixed `verified` list — human, process, empty id, and a bare string where a
  mapping belongs — plus a producer-defined `status`) and `trust-malformed.md`
  (every trust key the wrong shape, degrading to defaults).

### Changed

- The shared concept envelope grew its first fields since `tags`. They are
  **omitted when at their spec-defined default** — absent `status` means
  `stable`, absent `trust` means `unverified`, absent `stale` means not stale —
  so a bundle carrying no trust frontmatter emits byte-identical JSON to 0.6.2
  and existing agent parsers are unaffected
  ([ADR-0014](docs/adrs/0014-surfacing-okf-v02-semantics.md)).
- **`okq init` and `okq new` emit v0.2 trust frontmatter.** Scaffolded concepts
  now carry `status: draft` (or `stable` for the seed ADR) and
  `generated: { by: okq/<version>, at: <today> }` in the §7 agent form, and the
  root `index.md` declares `okf_version: "0.2"`. The v0.1 `timestamp` key is
  **no longer written**: v0.2 supersedes it and okq's own lint flagged it (L5) —
  the scaffold was failing the tool's own hygiene check.
- `--severity`'s help text is now neutral between `validate` and `lint`, which
  have different defaults (`warning` and `info`).
- Dependency refresh: clap 4.6.5, schemars 1.2.2, rustls 0.23.43, http 1.5.0,
  and 4 other transitive bumps.

## [0.6.2] — 2026-08-02

### Changed

- okq depends on **upstream `okf` 0.2.1** again, and the `okf-permissive` fork
  is retired ([ADR-0013](docs/adrs/0013-back-to-upstream-okf.md)). Upstream
  shipped OKF v0.2 on 2026-07-27 with a permissive concept-id rule — wider than
  the fork's — plus percent-decoded link targets, so the fork had nothing left
  to carry. Spaces, emoji, accents, and CJK in file names behave exactly as
  before; the change is where the data layer comes from.
- `okq validate` reports a new **portability warning** for a concept-id segment
  outside `[A-Za-z0-9_][A-Za-z0-9_.-]*` — such a name needs `<…>` or
  percent-encoding to link and may not survive every filesystem. It is a
  warning, never an error: the bundle stays conformant and exit codes are
  unchanged.
- File names okq used to reject now load with that warning instead: `:`, `*`,
  `?`, `"`, `<`, `>`, `|`, a leading `.` or `-`, and leading/trailing spaces.
  Only path separators (`/`, `\`), control characters, and `.`/`..` are still
  refused.

## [0.6.1] — 2026-07-31

### Fixed

- `okq get --field <FIELD>` no longer prints the `path:line` header above the
  value. It was going to **stdout**, so `$(okq get x --field title)` captured
  two lines and not the value — the opposite of what 0.6.0 advertised. `--field`
  is now the one selector that omits the header; every other view keeps it, and
  `--json` still reports `path`/`line` when you want the value *and* its
  location. The regression test asserted with `ends_with`, which a leading
  header satisfies; it now asserts stdout exactly.

## [0.6.0] — 2026-07-31

### Added

- `okq get <concept> --field <FIELD>` reads a single frontmatter field, the
  counterpart to `--section` for the frontmatter surface. Human output is the
  bare value (a string verbatim; anything else as YAML); `--json` narrows the
  envelope's `frontmatter` object to that one key. **Note:** this release also
  printed a `path:line` header to stdout, so the bare value was not in fact
  pipe-safe as described here — fixed in 0.6.1. Keys match case-insensitively with `-`/`_` treated as equivalent
  (`depends-on` ↔ `DEPENDS_ON`). A missing or ambiguous field exits **5**, the
  same code `--section` uses for the analogous cases (ADR-0004).

## [0.5.2] — 2026-07-25

A dependency-maintenance release; no behaviour changes.

### Changed

- Dependencies: `clap` 4.6.1 → 4.6.4, `ignore` 0.4.27 → 0.4.30, `regex` 1.12.4 →
  1.13.1, `serde` 1.0.228 → 1.0.229, `serde_json` 1.0.150 → 1.0.151, plus a
  refreshed `Cargo.lock` for the transitive tree.
- `--help` now says `[alias: doctor]` rather than `[aliases: doctor]` for
  `validate`, following clap 4.6.2's singular/plural fix. Cosmetic only — the
  alias itself is unchanged.

## [0.5.1] — 2026-07-25

**okq is on crates.io again.** `cargo install okq` had been stuck at 0.3.0 since
June: okq's data layer tracked a git-pinned fork of `okf`, and crates.io does not
allow git dependencies, so 0.4.0 and 0.5.0 shipped to GitHub only. The fork is
now published in its own right as
[`okf-permissive`](https://crates.io/crates/okf-permissive), so the dependency is
an ordinary versioned crate and the release path is unblocked.

### Changed

- **The `okf` git dependency is now `okf-permissive` 0.2.0 from crates.io.** It
  is the same code — the spaces and emoji/Unicode fork branches merged, with the
  library crate still named `okf` — so filename handling, resolution, and the
  graph behave exactly as they did in 0.5.0. Upstream `okf` has been quiet since
  its `0.1.0-alpha.1` release and our filename ticket is unanswered, so waiting
  on it is retired as a plan; see
  [ADR-0012](docs/adrs/0012-okf-permissive-crate.md), which supersedes ADR-0010.
- The README's "install from GitHub instead" workaround is gone; `cargo install
  okq`, `cargo binstall okq`, and `mise use cargo:okq` all get the latest again.

## [0.5.0] — 2026-07-07

An Obsidian-parity release: three features that make okq read an Obsidian vault
the way Obsidian does — resolving aliases, counting inline `#tags`, and telling a
genuinely broken link apart from a not-yet-created one. Built on the wikilink
support from 0.3.2; specs in `docs/features/{aliases,inline-tags,phantom-links}.md`
and the resolution-contract decision in
[ADR-0011](docs/adrs/0011-aliases-in-resolution.md).

### Added

- **Frontmatter aliases resolve concepts.** A note's `aliases:` (Obsidian's
  alternate names — a YAML list or a single scalar) now resolve everywhere a
  concept id does: `okq get Hooman`, `neighbors`, `backlinks`, and `path` accept
  an alias (case-insensitively), and a bare `[[Hooman]]` wikilink forms a real
  `wikilink` edge to the aliased note instead of a dead link. Aliases sit at the
  **lowest** resolver priority, so a real filename is never shadowed by another
  note's alias (ADR-0011); colliding aliases error as ambiguous. Spec:
  `docs/features/aliases.md`.
- **Inline `#tags` are first-class tags.** Obsidian-style `#tag` tokens in a
  concept body now count as tags, unified with the frontmatter `tags:` list, so
  `okq find --tag KGPortal` matches a note tagged only inline and `okq stats`
  counts them. The scanner skips code fences/spans, ignores tag-shaped non-tags
  (`#123`, `# heading`, URL fragments, `foo#bar`), supports nested `#area/work`,
  and lowercases for case-insensitive matching. The `tags` array in
  `get`/`find`/`search` output is the deduped union (frontmatter first, then
  inline, author order preserved). Spec: `docs/features/inline-tags.md`.

### Changed

- **`deadlinks` distinguishes *phantom* from *broken*.** A bare `[[Note]]` to a
  note that doesn't exist yet is a **phantom** — normal in an Obsidian vault,
  where you write links before creating notes — not an error. Each
  `okq.deadlinks/v1` record gains a `kind: "broken" | "phantom"` field, and
  **`deadlinks` now lists broken links only by default** (so it isn't thousands
  of false alarms on a vault); `--phantoms` includes phantoms and
  `--phantoms-only` lists just them. `--check` gates on the listed set (broken by
  default). ⚠️ Behavior change: the default `deadlinks` result set and default
  `--check` are narrower than before. A bundle whose bare links all resolve (e.g.
  okq's own `docs/`) is unaffected.
- **`okq stats` splits the health line.** `dead_links` now counts **broken** links
  only; a new `phantom_links` field (and a `Phantom links:` column in the human
  output) counts phantoms. The `okq.stats/v1` schema gains `phantom_links`.

### Notes

- `deadlinks/v1` and `stats/v1` schemas gain fields additively; the *default
  result set* of `deadlinks` narrows (see above). Everything else is backward
  compatible.

## [0.4.0] — 2026-07-07

The first tagged release since `v0.3.0`, so it ships everything below since then
— spaces (0.3.1), wikilinks (0.3.2), optional frontmatter (0.3.3), and the
emoji/Unicode filenames + dependency bumps of this entry. okq depends on the
temporary `okf` fork (ADR-0010), so this release is the GitHub Release + prebuilt
binaries; the crates.io publish stays paused until the fork lands upstream.

### Added

- **Emoji & Unicode in file names.** A concept may now live in a file named with
  emoji (`🚀 Launch.md`), accented Latin (`café.md`), or CJK (`设计.md`) — a
  leading emoji included. Such concepts load and are surfaced by
  `get`/`find`/`search`/graph like any other, and percent-encoded links to them
  (`Q1%20%F0%9F%9A%80%20Launch.md`) resolve. This widens the temporary `okf`
  fork's concept-id rule from an ASCII allowlist to a denylist (reject only
  control chars, `/`, `\`, and `: * ? " < > |`, plus a leading `.`/`-` or a
  leading/trailing space). See
  [`docs/features/emoji-filenames.md`](docs/features/emoji-filenames.md) and
  [ADR-0010](docs/adrs/0010-okf-unicode-filenames-fork.md).

### Changed

- Re-pin the `okf` dependency to the fork's permissive-filenames branch (a
  superset of the spaces branch). [ADR-0010](docs/adrs/0010-okf-unicode-filenames-fork.md)
  supersedes [ADR-0009](docs/adrs/0009-okf-spaces-fork.md).
- Dependencies: bump `ureq` 2.12.1 → 3.3.0 (the skill-install fetch is ported to
  the 3.x request/body API; still rustls, no system OpenSSL) and `ignore`
  0.4.26 → 0.4.27.

### Fixed

- `deadlinks` now reports **broken percent-encoded links** (e.g. a typo'd
  `Quarterly%20Reprot.md` or `%F0%9F…`-encoded target). The graph resolver
  percent-decodes a link target before classifying it — mirroring `okf` — so an
  encoded in-bundle link is judged by the concept it denotes, closing a gap the
  spaces work left (working encoded links resolved; broken ones slipped through).

## [0.3.3] — 2026-07-07

### Added

- **Optional frontmatter.** A Markdown file with no YAML frontmatter is a
  first-class concept: its `title` is inferred from the filename (the concept
  id's last segment, verbatim — no humanizing), so plain note folders are
  titled, searchable (the inferred title is indexed and boosted), and navigable
  like any other bundle. `get --frontmatter` still shows the file's true
  (empty) frontmatter — the inferred title is a display value, not a rewrite.
  Resolves [#6](https://github.com/mikevalstar/okq/issues/6). See
  [`docs/features/frontmatter-optional-title.md`](docs/features/frontmatter-optional-title.md).

### Changed

- The `title` field in the `get`, `find`, `search`, and `stats` `--json`
  envelopes is now **always present** (a string, no longer nullable/omitted),
  since every concept has an inferrable title. Consumers that special-cased a
  missing `title` no longer need to.

## [0.3.2] — 2026-07-07

### Added

- Obsidian-style **wikilinks** are now a graph edge source. `[[Note]]`,
  `[[Note|alias]]`, `[[Note#heading]]`, `[[Note#^block]]`, `[[folder/Note]]`, and
  `![[embeds]]` in a concept body become `wikilink` edges, so Obsidian vaults (and
  any `[[…]]`-linked bundle) are navigable with `neighbors`/`backlinks`/`path`/
  `orphans`/`deadlinks`. Resolution is lenient: a bare name matches a concept's
  filename anywhere in the bundle, case-insensitively; unresolved in-bundle
  targets are reported by `deadlinks`. Filter with `--edge wikilink`. Resolves
  [#5](https://github.com/mikevalstar/okq/issues/5). See
  [`docs/features/wikilinks.md`](docs/features/wikilinks.md).

## [0.3.1] — 2026-07-07

### Changed

- Depend on a temporary fork of `okf` ([mikevalstar/okf#1](https://github.com/mikevalstar/okf/pull/1),
  pinned by commit) that permits optional spaces in concept file names, so
  documents like `Quarterly Report.md` load and their links resolve. Reverts to
  the crates.io release once upstream okf ships this. See
  [`docs/adrs/0009-okf-spaces-fork.md`](docs/adrs/0009-okf-spaces-fork.md).

## [0.3.0] — 2026-06-27

### Added

- `okq validate` (alias `okq doctor`) — report OKF conformance issues: docs okq
  can't parse, concepts missing the required `type`, malformed reserved files, and
  unresolved links, each with severity, path, and reason. `--check` gates CI (exit
  3 on any error), `--severity <error|warning|info>` sets the display floor, and
  `--json` emits the `okq.validate/v1` contract. Surfaces the docs okq otherwise
  loads-but-skips silently. See [`docs/features/validate.md`](docs/features/validate.md).
- `okq index` — regenerate the `index.md` directory listings from the bundle's
  concepts: per-directory folder links and a concept table, written into a fenced
  block so surrounding prose (and the root's `okf_version`) is preserved.
  Idempotent; `--check` fails CI (exit 3) on a stale listing; `--json` emits
  `okq.index/v1`. Completes the authoring loop (`init` → `new` → `index`). See
  [`docs/features/index-command.md`](docs/features/index-command.md).

### Added

- `okq skills install` / `okq skills list` — install and update the bundled
  `okq-*` agent skills (okq-explore, okq-write-okf, okq-maintain, okq-reference).
  Skills are embedded in the binary and written to a canonical `.agents/skills/`,
  then symlinked into `.claude/skills/`. Flags: `--global`, `--from-repo`,
  `--via-skills-sh`. See [`docs/features/skills-install.md`](docs/features/skills-install.md).
- The four `okq-*` agent skills themselves, under [`skills/`](skills/), teaching an
  agent to use okq ([`docs/features/skills.md`](docs/features/skills.md)).

### Notes

- `okq skills install --from-repo` is the only command that uses the network, an
  opt-in exception to the local-first contract ([ADR-0007](docs/adrs/0007-opt-in-network-for-skill-install.md));
  every query command remains offline and deterministic.
- Project scope settled: no MCP server, and vector search remains evidence-gated
  and unplanned ([ADR-0008](docs/adrs/0008-scope-non-goals.md)).

## [0.1.2] — 2026-06-27

### Added

- `.okqignore` support — exclude files from a bundle with full `.gitignore`
  syntax (nested, negation, anchoring), plus a `--no-ignore` escape hatch on every
  command ([ADR-0006](docs/adrs/0006-okqignore-filtering.md),
  [`docs/features/okqignore.md`](docs/features/okqignore.md)).

## [0.1.1] — 2026-06-26

### Added

- Tag-triggered release workflow: publish to crates.io via Trusted Publishing
  (OIDC) and attach prebuilt binaries to the GitHub Release.

## [0.1.0] — 2026-06-26

Initial public beta. The full command surface is implemented, tested, and
dogfooded against this repo's own `docs/` bundle.

### Added

- **Read & search:** `get` (with `--section`/`--frontmatter`/`--body`), `find`
  (`--tag`/`--type`/`--where`/`--match`/`--regex`), and ranked section-level
  `search` (Tantivy BM25, cached in the XDG cache dir).
- **Graph:** `neighbors`, `backlinks`, `path`, `orphans`, `deadlinks` over typed
  edges (inline links + frontmatter relations).
- **Health & contract:** `stats`, `--check` CI gating (exit 3) on
  `orphans`/`deadlinks`, and `schema` (JSON Schema for every `--json` envelope).
- **Scaffold & author:** `okq init` (OKF bundle starter) and `okq new <type>`
  (one concept from an embedded template).
- Agent-runnable across the board: `--json` everywhere, a stable exit-code
  taxonomy ([ADR-0004](docs/adrs/0004-exit-code-taxonomy.md)), and token-frugal
  `path:line` output.

[Unreleased]: https://github.com/mikevalstar/okq/compare/v0.12.0...HEAD
[0.12.0]: https://github.com/mikevalstar/okq/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/mikevalstar/okq/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/mikevalstar/okq/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/mikevalstar/okq/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/mikevalstar/okq/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/mikevalstar/okq/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/mikevalstar/okq/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/mikevalstar/okq/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/mikevalstar/okq/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/mikevalstar/okq/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/mikevalstar/okq/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/mikevalstar/okq/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/mikevalstar/okq/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/mikevalstar/okq/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/mikevalstar/okq/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/mikevalstar/okq/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/mikevalstar/okq/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/mikevalstar/okq/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/mikevalstar/okq/releases/tag/v0.1.0
