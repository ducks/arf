use arf_cli::{Roadmap, Spec, Store, ROADMAP_TEMPLATE, SPEC_TEMPLATE};
use assert_cmd::Command;
use assert_fs::TempDir;
use std::fs;

#[test]
fn ordinary_directory_roundtrip_no_git_and_no_overwrite() {
    let temp = TempDir::new().unwrap();
    let store = Store::new(temp.path());
    store.init().unwrap();
    store.init().unwrap();
    assert!(!temp.path().join(".git").exists());
    assert!(!temp.path().join(".arf/.git").exists());
    store.write_spec("first-step", SPEC_TEMPLATE).unwrap();
    store.write_roadmap(ROADMAP_TEMPLATE).unwrap();
    assert_eq!(store.check(false).unwrap(), 1);
    assert!(store.check(true).is_err());
    assert!(store.write_spec("first-step", SPEC_TEMPLATE).is_err());
    assert!(store.write_roadmap(ROADMAP_TEMPLATE).is_err());
    assert!(store.spec("../escape").is_err());
    assert!(store.write_spec("../escape", SPEC_TEMPLATE).is_err());
    assert_eq!(store.list().unwrap(), vec!["first-step"]);
    let output = Command::cargo_bin("arf")
        .unwrap()
        .current_dir(temp.path())
        .args(["spec", "show", "first-step", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["data"]["status"], "draft");
    Command::cargo_bin("arf")
        .unwrap()
        .current_dir(temp.path())
        .args(["check", "--ready", "--json"])
        .assert()
        .failure()
        .stdout("");
    Command::cargo_bin("arf")
        .unwrap()
        .current_dir(temp.path())
        .arg("record")
        .assert()
        .failure();
}
#[test]
fn readiness_schema_and_dependency_failures() {
    let mut spec: Spec = toml::from_str(SPEC_TEMPLATE).unwrap();
    spec.status = arf_cli::Status::Ready;
    assert!(spec.validate(false).is_err());
    spec.context.open_questions.clear();
    spec.context
        .evidence
        .push("src/main.rs: existing entry point".into());
    spec.validate(true).unwrap();
    spec.context.acceptance.clear();
    assert!(spec.validate(true).is_err());
    assert!(toml::from_str::<Spec>(&format!("unexpected = true\n{SPEC_TEMPLATE}")).is_err());
    let mut roadmap: Roadmap = toml::from_str(ROADMAP_TEMPLATE).unwrap();
    roadmap.steps[0].depends_on.push("missing".into());
    assert!(roadmap.validate(false).is_err());
    roadmap.steps[0].depends_on = vec!["first-step".into()];
    assert!(roadmap.validate(false).is_err());
    roadmap.steps[0].depends_on.clear();
    roadmap.steps.push(arf_cli::Step {
        order: 2,
        spec: "second-step".into(),
        summary: "Second".into(),
        depends_on: vec!["first-step".into()],
    });
    roadmap.validate(false).unwrap();
    roadmap.steps[0].depends_on.push("second-step".into());
    assert!(roadmap.validate(false).is_err());
    roadmap.steps[0].depends_on.clear();
    roadmap.steps[1].spec = "first-step".into();
    assert!(roadmap.validate(false).is_err());
}
#[test]
fn missing_references_and_legacy_worktree_are_preserved() {
    let temp = TempDir::new().unwrap();
    let store = Store::new(temp.path());
    store.init().unwrap();
    assert!(store.write_roadmap(ROADMAP_TEMPLATE).is_err());
    assert!(!temp.path().join(".arf/roadmap.arf").exists());
    fs::write(temp.path().join(".arf/.git"), "gitdir: preserved").unwrap();
    assert!(store.init().is_err());
    assert!(store.write_spec("first-step", SPEC_TEMPLATE).is_err());
    assert_eq!(
        fs::read_to_string(temp.path().join(".arf/.git")).unwrap(),
        "gitdir: preserved"
    );
}
#[cfg(unix)]
#[test]
fn symlink_directory_and_documents_are_refused() {
    use std::os::unix::fs::symlink;
    let temp = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    symlink(outside.path(), temp.path().join(".arf")).unwrap();
    assert!(Store::new(temp.path()).init().is_err());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    fs::remove_file(temp.path().join(".arf")).unwrap();
    let store = Store::new(temp.path());
    store.init().unwrap();
    fs::write(outside.path().join("spec"), SPEC_TEMPLATE).unwrap();
    symlink(
        outside.path().join("spec"),
        temp.path().join(".arf/specs/linked.arf"),
    )
    .unwrap();
    assert!(store.spec("linked").is_err());
    assert!(store.write_spec("linked", SPEC_TEMPLATE).is_err());
}
#[test]
fn cli_writes_and_validates_ready_plan() {
    let temp = TempDir::new().unwrap();
    let mut spec: Spec = toml::from_str(SPEC_TEMPLATE).unwrap();
    spec.status = arf_cli::Status::Ready;
    spec.context.open_questions.clear();
    spec.context.evidence = vec!["Source inspection: src/main.rs".into()];
    fs::write(
        temp.path().join("input.toml"),
        toml::to_string(&spec).unwrap(),
    )
    .unwrap();
    let mut roadmap: Roadmap = toml::from_str(ROADMAP_TEMPLATE).unwrap();
    roadmap.status = arf_cli::Status::Ready;
    fs::write(
        temp.path().join("plan.toml"),
        toml::to_string(&roadmap).unwrap(),
    )
    .unwrap();
    for args in [
        vec!["init"],
        vec!["spec", "new", "first-step", "--from", "input.toml"],
        vec!["roadmap", "new", "--from", "plan.toml"],
        vec!["check", "--ready"],
    ] {
        Command::cargo_bin("arf")
            .unwrap()
            .current_dir(temp.path())
            .args(args)
            .assert()
            .success();
    }
}
