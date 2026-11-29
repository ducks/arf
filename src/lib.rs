//! Versioned ARF planning documents and ordinary-directory storage.
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const SPEC_TEMPLATE: &str = include_str!("../templates/spec.arf");
pub const ROADMAP_TEMPLATE: &str = include_str!("../templates/roadmap.arf");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Ready,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub schema_version: u32,
    pub status: Status,
    pub what: String,
    pub why: String,
    pub how: String,
    pub backup: String,
    pub context: SpecContext,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecContext {
    pub scope: Vec<String>,
    pub non_goals: Vec<String>,
    pub inputs: String,
    pub outputs: String,
    pub acceptance: Vec<String>,
    pub tests: Vec<String>,
    pub evidence: Vec<String>,
    pub risks: Vec<String>,
    pub open_questions: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roadmap {
    pub schema_version: u32,
    pub status: Status,
    pub what: String,
    pub why: String,
    pub steps: Vec<Step>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub order: u32,
    pub spec: String,
    pub summary: String,
    pub depends_on: Vec<String>,
}
fn nonempty(value: &str) -> Result<()> {
    ensure!(!value.trim().is_empty(), "required text is empty");
    Ok(())
}
fn items(values: &[String], required: bool) -> Result<()> {
    ensure!(!required || !values.is_empty(), "required list is empty");
    for value in values {
        nonempty(value)?;
    }
    Ok(())
}
pub fn valid_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name.len() <= 100
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'),
        "names must use lowercase letters, digits, hyphens or underscores (1-100 bytes)"
    );
    Ok(())
}
impl Spec {
    pub fn validate(&self, ready: bool) -> Result<()> {
        ensure!(self.schema_version == 2, "unsupported spec schema version");
        ensure!(!ready || self.status == Status::Ready, "spec is a draft");
        for v in [
            &self.what,
            &self.why,
            &self.how,
            &self.backup,
            &self.context.inputs,
            &self.context.outputs,
        ] {
            nonempty(v)?;
        }
        for (v, required) in [
            (&self.context.scope, true),
            (&self.context.non_goals, false),
            (&self.context.acceptance, true),
            (&self.context.tests, true),
            (&self.context.evidence, false),
            (&self.context.risks, false),
            (&self.context.open_questions, false),
        ] {
            items(v, required)?;
        }
        if self.status == Status::Ready {
            ensure!(
                self.context.open_questions.is_empty(),
                "ready spec has unresolved questions"
            );
            ensure!(
                !self.context.evidence.is_empty(),
                "ready spec needs source evidence"
            );
        }
        Ok(())
    }
}
impl Roadmap {
    pub fn validate(&self, ready: bool) -> Result<()> {
        ensure!(
            self.schema_version == 2,
            "unsupported roadmap schema version"
        );
        ensure!(!ready || self.status == Status::Ready, "roadmap is a draft");
        nonempty(&self.what)?;
        nonempty(&self.why)?;
        ensure!(!self.steps.is_empty(), "roadmap has no steps");
        let mut names = BTreeMap::new();
        for step in &self.steps {
            valid_name(&step.spec)?;
            nonempty(&step.summary)?;
            ensure!(step.order > 0, "step order must be positive");
            ensure!(
                names.insert(&step.spec, step.order).is_none(),
                "duplicate step: {}",
                step.spec
            );
        }
        for step in &self.steps {
            let mut seen = std::collections::HashSet::new();
            for dep in &step.depends_on {
                ensure!(seen.insert(dep), "duplicate dependency: {dep}");
                let order = names
                    .get(dep)
                    .with_context(|| format!("missing dependency: {dep}"))?;
                ensure!(
                    *order < step.order,
                    "dependency must have earlier order: {dep}"
                );
            }
        }
        Ok(())
    }
}
/// Storage is rooted explicitly at a project; no Git subprocesses or discovery.
pub struct Store {
    root: PathBuf,
}
impl Store {
    pub fn new(project: &Path) -> Self {
        Self {
            root: project.join(".arf"),
        }
    }
    fn guard(&self) -> Result<()> {
        for path in [&self.root, &self.root.join("specs")] {
            if let Ok(meta) = fs::symlink_metadata(path) {
                ensure!(
                    meta.is_dir() && !meta.file_type().is_symlink(),
                    "ARF directories must be ordinary directories"
                );
            }
        }
        ensure!(fs::symlink_metadata(self.root.join(".git")).is_err(), "legacy .arf Git worktree detected; preserve it and follow README migration instructions");
        Ok(())
    }
    pub fn init(&self) -> Result<()> {
        self.guard()?;
        fs::create_dir_all(self.root.join("specs"))?;
        Ok(())
    }
    fn read(&self, path: &Path) -> Result<String> {
        self.guard()?;
        ensure!(
            !fs::symlink_metadata(path)?.file_type().is_symlink(),
            "ARF documents must not be symlinks"
        );
        fs::read_to_string(path).context("cannot read ARF document")
    }
    fn write_new(&self, path: &Path, text: &str) -> Result<()> {
        self.guard()?;
        ensure!(self.root.join("specs").is_dir(), "run arf init first");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .context("cannot create document (existing files are never overwritten)")?;
        if let Err(e) = file.write_all(text.as_bytes()) {
            let _ = fs::remove_file(path);
            return Err(e.into());
        }
        Ok(())
    }
    pub fn spec(&self, name: &str) -> Result<Spec> {
        valid_name(name)?;
        let spec: Spec =
            toml::from_str(&self.read(&self.root.join("specs").join(format!("{name}.arf")))?)?;
        spec.validate(false)?;
        Ok(spec)
    }
    pub fn write_spec(&self, name: &str, text: &str) -> Result<()> {
        valid_name(name)?;
        let spec: Spec = toml::from_str(text)?;
        spec.validate(false)?;
        self.write_new(
            &self.root.join("specs").join(format!("{name}.arf")),
            &toml::to_string_pretty(&spec)?,
        )
    }
    pub fn roadmap(&self) -> Result<Roadmap> {
        let roadmap: Roadmap = toml::from_str(&self.read(&self.root.join("roadmap.arf"))?)?;
        self.check_roadmap(&roadmap, false)?;
        Ok(roadmap)
    }
    fn check_roadmap(&self, roadmap: &Roadmap, ready: bool) -> Result<()> {
        roadmap.validate(ready)?;
        for step in &roadmap.steps {
            self.spec(&step.spec)?
                .validate(ready || roadmap.status == Status::Ready)
                .with_context(|| format!("spec {}", step.spec))?;
        }
        Ok(())
    }
    pub fn write_roadmap(&self, text: &str) -> Result<()> {
        let roadmap: Roadmap = toml::from_str(text)?;
        self.check_roadmap(&roadmap, false)?;
        self.write_new(
            &self.root.join("roadmap.arf"),
            &toml::to_string_pretty(&roadmap)?,
        )
    }
    pub fn list(&self) -> Result<Vec<String>> {
        self.guard()?;
        let mut names = Vec::new();
        for entry in fs::read_dir(self.root.join("specs"))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "arf") {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .context("invalid spec name")?;
                valid_name(name)?;
                names.push(name.to_owned());
            }
        }
        names.sort();
        Ok(names)
    }
    pub fn check(&self, ready: bool) -> Result<usize> {
        let names = self.list()?;
        if names.is_empty() {
            bail!("no specs to validate");
        }
        for name in &names {
            self.spec(name)?
                .validate(ready)
                .with_context(|| format!("spec {name}"))?;
        }
        self.check_roadmap(&self.roadmap()?, ready)?;
        Ok(names.len())
    }
}
