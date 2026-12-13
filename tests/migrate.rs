use assert_cmd::Command;
use serde_json::Value;
use std::{fs, path::Path};
use tempfile::tempdir;

fn cli(root: &Path) -> Command {
    let mut command = Command::cargo_bin("okq").unwrap();
    command
        .arg("--bundle")
        .arg(root)
        .env_remove("OKQ_NO_VERSION_WARNING");
    command
}

fn report(root: &Path, args: &[&str]) -> Value {
    let out = cli(root)
        .args(["migrate", "--json"])
        .args(args)
        .assert()
        .success();
    serde_json::from_slice(&out.get_output().stdout).unwrap()
}

#[test]
fn brief_warning_keeps_stdout_clean_and_is_optional() {
    let d = tempdir().unwrap();
    let root = d.path();
    for v in [None, Some("0.2"), Some("0.3")] {
        if let Some(v) = v {
            fs::write(
                root.join("index.md"),
                format!("---\nokf_version: \"{v}\"\n---\n"),
            )
            .unwrap();
        }
        let a = cli(root).args(["stats", "--json"]).assert().success();
        let out = a.get_output();
        assert!(serde_json::from_slice::<Value>(&out.stdout).is_ok());
        let err = String::from_utf8_lossy(&out.stderr);
        if v == Some("0.3") {
            assert!(err.is_empty());
        } else {
            assert_eq!(err.lines().count(), 1);
            assert!(err.contains("okq migrate"));
        }
        cli(root)
            .env("OKQ_NO_VERSION_WARNING", "1")
            .arg("stats")
            .assert()
            .success()
            .stderr("");
        cli(root)
            .args(["spec", "--section", "5.3 Trust tiers"])
            .assert()
            .success()
            .stderr("");
    }
}

#[test]
fn fallback_paths_preserve_bytes_and_the_version_changes_last() {
    let d = tempdir().unwrap();
    let root = d.path();
    fs::create_dir(root.join("sub")).unwrap();
    let index = "---\r\nokf_version: '0.2' # retain\r\n---\r\n# Home\r\n";
    fs::write(root.join("index.md"), index).unwrap();
    fs::write(root.join("data.md"), "---\ntype: table\n---\n").unwrap();
    let file = root.join("sub/note.md");
    let text = "---\ntype: doc\nx-note: data.md # unchanged\nsources: [{resource: 'data.md#part', author: 'team:docs'}]\nresource: data.md # comment\n---\n\ndata.md\n";
    fs::write(&file, text).unwrap();
    let r = report(root, &["--dry-run", "--to", "0.3"]);
    assert_eq!(r, report(root, &[]));
    assert_eq!(r["schema"], "okq.migrate/v1");
    assert_eq!(r["tasks"][0]["line"], 4);
    assert_eq!(r["tasks"][0]["field"], "sources[0].resource");
    assert_eq!(r["tasks"][2]["code"], "declare_version");
    cli(root).args(["migrate", "--check"]).assert().code(3);
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    assert_eq!(fs::read_to_string(root.join("index.md")).unwrap(), index);
    let r = report(root, &["--write"]);
    assert_eq!(r["complete"], true);
    assert_eq!(r["tasks"][0]["action"], "applied");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        text.replace("'data.md#part'", "'/data.md#part'")
            .replace("resource: data.md", "resource: /data.md")
    );
    assert_eq!(
        fs::read_to_string(root.join("index.md")).unwrap(),
        index.replace("0.2", "0.3")
    );
    assert_eq!(report(root, &["--write"])["tasks"], serde_json::json!([]));
    cli(root).args(["migrate", "--check"]).assert().success();
}

#[test]
fn manual_tasks_guide_the_agent_and_hold_back_the_version() {
    let d = tempdir().unwrap();
    let root = d.path();
    let text = "---\ntype: doc\ntimestamp: 2025-01-01\ngenerated: {by: 'process:writer', at: 2026-01-01}\nverified: {by: 'human:m', at: 2025-01-02}\n---\n\n# Citations\n[1] Source\n";
    fs::write(root.join("note.md"), text).unwrap();
    fs::write(root.join("plain.md"), "# Notes\n").unwrap();
    let r = report(root, &["--write"]);
    assert_eq!(r["complete"], false);
    let tasks = r["tasks"].as_array().unwrap();
    for code in [
        "legacy_timestamp",
        "legacy_citations",
        "past_review",
        "untyped_markdown",
    ] {
        let t = tasks.iter().find(|t| t["code"] == code).unwrap();
        assert!(t["instruction"].as_str().unwrap().len() > 20);
        assert!(t["path"].is_string());
    }
    assert_eq!(tasks.last().unwrap()["action"], "deferred");
    assert!(!root.join("index.md").exists());
    assert_eq!(fs::read_to_string(root.join("note.md")).unwrap(), text);
    fs::write(root.join("note.md"), "---\ntype: doc\n---\n").unwrap();
    assert_eq!(
        report(root, &["--write", "--allow-untyped"])["complete"],
        true
    );
    assert_eq!(
        fs::read_to_string(root.join("plain.md")).unwrap(),
        "# Notes\n"
    );
}

#[test]
fn existing_root_metadata_is_preserved_and_ignores_are_respected() {
    let d = tempdir().unwrap();
    let root = d.path();
    fs::write(root.join(".okqignore"), "private.md\n").unwrap();
    fs::write(root.join("private.md"), "# Private\n").unwrap();
    let index = "---\ntitle: Home # keep\n---\n\n# Home\n";
    fs::write(root.join("index.md"), index).unwrap();
    assert_eq!(
        report(root, &["--no-ignore"])["tasks"][0]["code"],
        "untyped_markdown"
    );
    assert_eq!(report(root, &["--write"])["complete"], true);
    assert_eq!(
        fs::read_to_string(root.join("index.md")).unwrap(),
        index.replace("# keep", "# keep\nokf_version: \"0.3\"")
    );
}

#[test]
fn invalid_or_newer_bundles_do_not_get_relabelled() {
    let d = tempdir().unwrap();
    let root = d.path();
    for index in ["---\nokf_version: \"0.4\"\n---\n", "---\nbad: [\n---\n"] {
        fs::write(root.join("index.md"), index).unwrap();
        assert_eq!(report(root, &["--write"])["complete"], false);
        assert_eq!(fs::read_to_string(root.join("index.md")).unwrap(), index);
    }
    for args in [
        ["--check", "--write"],
        ["--dry-run", "--write"],
        ["--to", "0.4"],
    ] {
        cli(root).arg("migrate").args(args).assert().code(2);
    }
}

#[test]
fn partial_migration_roots_only_fallbacks_and_can_resume() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("index.md"), "---\nokf_version: 0.2\n---\n").unwrap();
    fs::write(root.join("plain.md"), "Not classified yet").unwrap();
    for file in ["data.md", "sub/data.md", "original.md"] {
        fs::write(root.join(file), "---\ntype: doc\n---\n").unwrap();
    }
    let path = root.join("sub/child.md");
    fs::write(
        &path,
        "---\ntype: doc\nresource: data.md\nsources: [{resource: original.md}]\n---\n",
    )
    .unwrap();
    let r = report(root, &["--write"]);
    assert_eq!(r["complete"], false);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "---\ntype: doc\nresource: data.md\nsources: [{resource: /original.md}]\n---\n"
    );
    assert!(
        fs::read_to_string(root.join("index.md"))
            .unwrap()
            .contains("0.2")
    );
    fs::write(root.join("plain.md"), "---\ntype: note\n---\n").unwrap();
    assert_eq!(report(root, &["--write"])["complete"], true);
    cli(root).args(["validate", "--check"]).assert().success();
}

#[cfg(unix)]
#[test]
fn symlinked_root_index_never_changes_the_external_file() {
    let dir = tempdir().unwrap();
    let other = tempdir().unwrap();
    let index = other.path().join("external.md");
    fs::write(&index, "# Outside\n").unwrap();
    std::os::unix::fs::symlink(&index, dir.path().join("index.md")).unwrap();
    assert_eq!(report(dir.path(), &["--write"])["complete"], false);
    assert_eq!(fs::read_to_string(index).unwrap(), "# Outside\n");
}
