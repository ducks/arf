# arf

Write specifications and roadmaps for humans and agents. ARF stores versioned
TOML documents in an ordinary `.arf/` directory inside your project:

```text
.arf/
├── roadmap.arf
└── specs/
    └── first-step.arf
```

No separate branch, Git worktree, model service, or execution engine. Commit
`.arf/` with the rest of your project, or ignore it if you prefer local plans.
Git is not required. Commands use the current directory; `--project PATH`
selects a different project explicitly, including from a subdirectory.

## Install and use

This redesign is in the source tree; older published binaries have the previous
reasoning-tracker interface. Build this version with stable Rust:

```sh
cargo install --path . --locked
arf init
arf template spec > /tmp/spec.toml
# Edit the draft: scope, contracts, acceptance tests, source evidence, risks.
arf spec new first-step --from /tmp/spec.toml
arf template roadmap > /tmp/roadmap.toml
# Edit the roadmap: refer to existing specs and order their dependencies.
arf roadmap new --from /tmp/roadmap.toml
arf check
arf spec list --json
arf spec show first-step
arf roadmap show --json
```

Edit existing `.arf` files with your editor or agent. Creation commands refuse
all overwrites. `arf check --ready` requires all documents to be marked `ready`,
with evidence and no unresolved spec questions. Validation checks structure and
references; it cannot establish that a plan is correct or its tests sufficient.
Templates deliberately start as drafts. No model is called: your agent or you
write the content, and ARF provides the format, persistence and checks.

Global `--json` emits schema-versioned JSON on stdout. Runtime errors go to
stderr; Clap's help and argument errors retain normal CLI formatting. Human
output uses plain text without color or terminal control codes.

See [SPEC.md](SPEC.md) for the contract. The repository-local
[authoring skill](skills/arf-plan/SKILL.md) guides agents through examining a
codebase and writing a bounded spec/roadmap. It is not installed globally.

## Breaking change and existing data

Reasoning records, `record`, `why`, `log`, `graph`, `diff`, `browse`, `export`,
and `sync` have been retired. ARF never runs Git or changes your branches.
Legacy files remain untouched. Old unversioned specs need explicit conversion
to schema 2; they are not silently interpreted as the new format.

If `.arf/.git` exists, this version refuses the old worktree. First inspect and
back up its contents, including uncommitted and untracked files. Use Git's
normal worktree tooling to move that worktree to a safe location outside the
project (`git worktree move .arf ../project-arf-history`, with a new destination),
then run `arf init`. Keep the old branch and worktree until you have reviewed and
converted any plans you want to retain. No automatic deletion or migration is
performed. Remove the old `.arf/` ignore entry (including `.git/info/exclude` or
global ignores) if you want to track plans alongside source code.

Other tools that create the old ARF branch or generate unversioned documents,
including existing lok/finna workflows, require adaptation. This change does
not silently change their behavior.

## Development

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

Original code is MIT licensed. Existing historical documentation under
`docs/trail/` is an archived reasoning trail, not the current interface.
