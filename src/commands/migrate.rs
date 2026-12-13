//! Plan a migration before editing. The root declaration is the last write:
//! until then the old path fallback and untyped-note queries still work.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use okf::{Bundle, BundleMetadata, Document, Frontmatter, Value};
use schemars::JsonSchema;
use serde::Serialize;

use crate::{cli::MigrateArgs, error::AppError, ignore::IgnoreSet};

const TARGET: &str = "0.3";

/// Read only the root metadata, without scanning the tree a second time.
pub fn warn_version(root: &Path) {
    if !root.is_dir() || std::env::var("OKQ_NO_VERSION_WARNING").as_deref() == Ok("1") {
        return;
    }
    let path = root.join("index.md");
    let version = path
        .is_file()
        .then(|| {
            if path.is_symlink() {
                return None;
            }
            let doc = Document::parse(&fs::read_to_string(path).ok()?).ok()?;
            BundleMetadata::from_frontmatter(doc.frontmatter).okf_version
        })
        .flatten();
    let label = match version.as_deref() {
        Some(TARGET) => return,
        Some(v @ ("0.1" | "0.2")) => v,
        Some(_) => {
            eprintln!(
                "okq: warning: unknown OKF version. Check index.md against `okq spec` before migrating."
            );
            return;
        }
        None => "unversioned",
    };
    eprintln!(
        "okq: warning: OKF {label}. Run `okq migrate` on this bundle to preview 0.3 changes (`--json` for agents)."
    );
}

#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Action {
    /// Safe to apply with --write.
    Planned,
    Applied,
    /// Resolve before switching the bundle version.
    Manual,
    /// Important context, but does not block the version change.
    Review,
    /// Version update awaits manual decisions.
    Deferred,
}

#[derive(Serialize, JsonSchema)]
struct Task {
    code: &'static str,
    action: Action,
    path: String,
    /// One-based line, or 1 for a whole-file issue.
    line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<String>,
    instruction: String,
}

impl Task {
    fn new(
        code: &'static str,
        action: Action,
        path: &str,
        line: usize,
        instruction: impl Into<String>,
    ) -> Self {
        Self {
            code,
            action,
            path: path.into(),
            line,
            instruction: instruction.into(),
            field: None,
            before: None,
            after: None,
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    schema: &'static str,
    /// Original declaration. Null for an unversioned bundle.
    from: Option<String>,
    to: &'static str,
    /// Whether the bundle is on the target version after this invocation.
    pub complete: bool,
    tasks: Vec<Task>,
    next_steps: Vec<&'static str>,
}

impl Report {
    pub fn render(&self, w: &mut impl Write) -> std::io::Result<()> {
        writeln!(
            w,
            "OKF {} → {} ({})",
            self.from.as_deref().unwrap_or("unversioned"),
            self.to,
            if self.complete {
                "current"
            } else {
                "migration pending"
            }
        )?;
        for t in &self.tasks {
            let action = match t.action {
                Action::Planned => "planned",
                Action::Applied => "applied",
                Action::Review => "review",
                Action::Manual => "manual",
                Action::Deferred => "deferred",
            };
            write!(w, "{action:8} {}:{}  {}", t.path, t.line, t.code)?;
            if let Some(field) = &t.field {
                write!(w, "  {field}")?;
            }
            if let Some(after) = &t.after {
                write!(
                    w,
                    "  {} → {after}",
                    t.before.as_deref().unwrap_or("(absent)")
                )?;
            }
            writeln!(w, "\n          {}", t.instruction)?;
        }
        for step in &self.next_steps {
            writeln!(w, "- {step}")?;
        }
        Ok(())
    }
}

struct Edit {
    path: PathBuf,
    original: Option<String>,
    updated: String,
}

impl Edit {
    // Replace one file atomically. Never write through a symlink or overwrite
    // content that changed between inspection and application.
    fn apply(&self) -> Result<(), AppError> {
        let dir = self.path.parent().expect("bundle-relative file");
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(self.updated.as_bytes())?;
        if let Some(original) = &self.original {
            let meta = fs::symlink_metadata(&self.path)?;
            if !meta.is_file() || fs::read_to_string(&self.path)? != *original {
                return Err(AppError::Io(format!(
                    "{} changed during migration. Rerun the preview.",
                    self.path.display()
                )));
            }
            temp.as_file().set_permissions(meta.permissions())?;
            temp.persist(&self.path).map_err(|e| e.error)?;
        } else {
            temp.persist_noclobber(&self.path).map_err(|e| e.error)?;
        }
        Ok(())
    }
}

fn field_line(text: &str, key: &str) -> usize {
    text.lines()
        .position(|l| l.starts_with(key) && l[key.len()..].trim_start().starts_with(':'))
        .map_or(1, |i| i + 1)
}

// Rather than emitting whole YAML mappings, try just the scalar in the
// original bytes. Accept only a change matching the expected parsed document.
fn patch_scalar(
    text: &str,
    old: &str,
    new: &str,
    expected: &Frontmatter,
) -> Option<(String, usize)> {
    if old.is_empty() || old.contains(['\n', '\r']) {
        return None;
    }
    let mut offset = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if i > 0 && line.trim() == "---" {
            break;
        }
        for (start, _) in line.match_indices(old) {
            let pos = offset + start;
            let mut candidate = text.to_string();
            candidate.replace_range(pos..pos + old.len(), new);
            if let Ok(doc) = Document::parse(&candidate)
                && doc.frontmatter.as_mapping() == expected.as_mapping()
            {
                return Some((candidate, i + 1));
            }
        }
        offset += line.len();
    }
    None
}

fn version_edit(text: &str, version: Option<&str>) -> Option<(String, usize)> {
    let doc = Document::parse(text).ok()?;
    let mut fm = doc.frontmatter;
    fm.set("okf_version", Value::String(TARGET.into()));
    if let Some(old) = version {
        return patch_scalar(text, old, TARGET, &fm)
            .or_else(|| patch_scalar(text, old, "\"0.3\"", &fm));
    }
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut updated = text.to_string();
    // Append the key so the original mapping order is unchanged. Validate
    // the parsed result even when the input uses unusual YAML syntax.
    let (offset, line, header) = if Document::has_frontmatter_block(text) {
        let mut offset = 0;
        let (i, _) = text.split_inclusive('\n').enumerate().find(|(i, l)| {
            if *i > 0 && l.trim() == "---" {
                return true;
            }
            offset += l.len();
            false
        })?;
        (offset, i + 1, format!("okf_version: \"0.3\"{nl}"))
    } else {
        (0, 2, crate::templates::VERSION_HEADER.replace('\n', nl))
    };
    updated.insert_str(offset, &header);
    (Document::parse(&updated).ok()?.frontmatter.as_mapping() == fm.as_mapping())
        .then_some((updated, line))
}

fn inspect_concept(
    bundle: &Bundle,
    c: &okf::Concept,
    path: &str,
    tasks: &mut Vec<Task>,
) -> Result<Option<Edit>, AppError> {
    let fm = &c.document.frontmatter;
    let paths: Vec<_> = fm
        .path_fields()
        .into_iter()
        .filter_map(|(field, raw)| {
            let rooted = bundle.rooted_path_suggestion(&c.id, &raw)?;
            Some((field, raw, rooted))
        })
        .collect();
    let verified = fm.verified();
    let historical = verified.len() > fm.current_verifications().len();
    let incomplete = fm
        .get("verified")
        .is_some_and(|v| v.as_list().len() > verified.len());
    let citations =
        c.document.body.contains('#') && c.document.body.to_ascii_lowercase().contains("citations");
    let malformed = fm.stale_after().is_some_and(|f| !f.is_valid());
    if paths.is_empty()
        && !historical
        && !incomplete
        && !citations
        && !malformed
        && !fm.contains_key("timestamp")
    {
        return Ok(None);
    }
    let original = fs::read_to_string(&c.path)?;
    let mut note = |code, action, key, instruction: &str| {
        let mut task = Task::new(code, action, path, field_line(&original, key), instruction);
        task.field = Some(key.to_string());
        tasks.push(task);
    };
    if fm.contains_key("timestamp") {
        note(
            "legacy_timestamp",
            Action::Manual,
            "timestamp",
            "Compare timestamp with generated.at. Keep the last meaningful change and its actual author in generated, then remove timestamp. Ask the author if attribution is unknown.",
        );
    }
    if historical {
        note(
            "past_review",
            Action::Review,
            "verified",
            "Keep earlier reviews as history. Only reviews on or after generated.at count. Request another review if needed. Never advance an old verification date.",
        );
    }
    if incomplete {
        note(
            "incomplete_review",
            Action::Review,
            "verified",
            "Only complete by/at records count. Recover missing evidence from the reviewer or leave the record unverified.",
        );
    }
    if malformed {
        note(
            "invalid_deadline",
            Action::Review,
            "stale_after",
            "Confirm the intended deadline. Use YYYY-MM-DD or an RFC 3339 timestamp with an offset. Do not guess a timezone.",
        );
    }
    if citations
        && let Some(section) = crate::sections::parse_sections(
            &c.document.body,
            crate::sections::body_start_line(&original),
        )
        .into_iter()
        .find(|s| s.heading.eq_ignore_ascii_case("Citations"))
    {
        tasks.push(Task::new(
            "legacy_citations", Action::Manual, path, section.line,
            "Merge references into sources[].resource. Keep claim-level footnotes and existing sources. \
             Remove the legacy Citations section only after checking coverage.",
        ));
    }
    let mut updated = original.clone();
    let mut expected = fm.clone();
    for (field, raw, rooted) in paths {
        let mut next = expected.clone();
        let patch = if !c.path.is_symlink() && next.set_path_field(&field, &rooted) {
            patch_scalar(&updated, &raw, &rooted, &next)
        } else {
            None
        };
        let mut t = if let Some((new, line)) = patch {
            updated = new;
            expected = next;
            Task::new(
                "legacy_path",
                Action::Planned,
                path,
                line,
                "Anchor this path at the bundle root to preserve its target.",
            )
        } else {
            Task::new(
                "legacy_path",
                Action::Manual,
                path,
                field_line(&original, field.split(['.', '[']).next().unwrap()),
                "Review the source YAML and replace only this value. Confirm the rooted path resolves to the same file.",
            )
        };
        t.field = Some(field);
        t.before = Some(raw);
        t.after = Some(rooted);
        tasks.push(t);
    }
    Ok((updated != original).then(|| Edit {
        path: c.path.clone(),
        original: Some(original),
        updated,
    }))
}

pub fn run(root: &Path, args: &MigrateArgs, no_ignore: bool) -> Result<Report, AppError> {
    let bundle = Bundle::load(root)?;
    let ignore = IgnoreSet::load(root, no_ignore);
    let from = bundle.okf_version();
    let mut report = Report {
        schema: "okq.migrate/v1",
        from: from.map(String::from),
        to: TARGET,
        complete: from == Some(TARGET),
        tasks: Vec::new(),
        next_steps: Vec::new(),
    };
    if report.complete {
        return Ok(report);
    }
    let index = root.join("index.md");
    if !matches!(from, None | Some("0.1" | "0.2"))
        || index.is_symlink()
        || ignore.is_ignored(&index)
    {
        report.tasks.push(Task::new(
            "check_version", Action::Manual, "index.md", 1,
            "Check the root index and its version. Only local, included 0.1, 0.2 or unversioned indexes \
             are eligible. Never downgrade a newer bundle.",
        ));
        return Ok(report);
    }
    let relative = |p: &Path| {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let tasks = &mut report.tasks;
    let mut edits = Vec::new();
    // Validate with the target library. Untyped notes are handled separately:
    // their loss from queries is a choice, not a syntax error.
    let validation = okf_validator::validate_bundle_at_instant(&bundle, None);
    let mut invalid = std::collections::HashSet::new();
    for d in validation.diagnostics {
        let path = d.path.as_deref().unwrap_or(&index);
        if d.severity == okf_validator::Severity::Error && !ignore.is_ignored(path) {
            invalid.insert(path.to_path_buf());
            tasks.push(Task::new(
                "invalid_document",
                Action::Manual,
                &relative(path),
                1,
                format!("Repair the document and rerun validation. {}", d.message),
            ));
        }
    }
    for file in bundle.non_concepts() {
        if !ignore.is_ignored(&file.path) {
            let (action, instruction) = if args.allow_untyped {
                (
                    Action::Review,
                    "This file stays on disk and will be excluded from 0.3 queries.",
                )
            } else {
                (
                    Action::Manual,
                    "This file leaves query results in 0.3. Add a type matching similar concepts, \
                    or use --allow-untyped if all remaining untyped files are intentionally outside the knowledge base.",
                )
            };
            tasks.push(Task::new(
                "untyped_markdown",
                action,
                &relative(&file.path),
                1,
                instruction,
            ));
        }
    }
    for c in bundle.concepts() {
        if !ignore.is_ignored(&c.path)
            && !invalid.contains(&c.path)
            && let Some(edit) = inspect_concept(&bundle, c, &relative(&c.path), tasks)?
        {
            edits.push(edit);
        }
    }
    tasks.sort_by(|a, b| (&a.path, a.line, a.code).cmp(&(&b.path, b.line, b.code)));
    let blocked = tasks.iter().any(|t| t.action == Action::Manual);
    let original = match fs::read_to_string(&index) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let mut version = Task::new(
        "declare_version",
        Action::Planned,
        "index.md",
        2,
        "Set the root declaration last, after all blocking decisions.",
    );
    version.field = Some("okf_version".into());
    version.before = report.from.clone();
    version.after = Some(TARGET.into());
    if let Some((updated, line)) = version_edit(original.as_deref().unwrap_or(""), from) {
        version.line = line;
        if blocked {
            version.action = Action::Deferred;
        } else {
            edits.push(Edit {
                path: index,
                original,
                updated,
            });
        }
    } else {
        version.action = Action::Manual;
        version.instruction = "Check the root frontmatter. Use a single top-level okf_version key and preserve other metadata. \
            Resolve all other tasks first.".into();
    }
    tasks.push(version);
    if args.write {
        for edit in edits {
            edit.apply()?;
        }
        for t in tasks.iter_mut().filter(|t| t.action == Action::Planned) {
            t.action = Action::Applied;
            if t.code == "declare_version" {
                report.complete = true;
            }
        }
    }
    if tasks.iter().any(|t| t.action == Action::Manual) {
        report.next_steps.push("Resolve manual tasks from the source files. Preserve extension keys and review history. Ask for missing facts instead of inventing them.");
    }
    if !report.complete {
        report.next_steps.push(if args.allow_untyped {
            "Review the plan and run okq migrate --write --allow-untyped on this bundle."
        } else {
            "Review the plan and run okq migrate --write on this bundle. Only planned changes are automatic."
        });
    }
    report.next_steps.push("Verify with okq migrate --check, okq validate --check and okq deadlinks --check on the same bundle.");
    Ok(report)
}
