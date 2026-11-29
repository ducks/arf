---
name: arf-plan
description: Write bounded specifications and dependency-ordered roadmaps in ARF format after inspecting an existing codebase or requirements. Use for planning and implementation handoffs.
---

# ARF planning

Read repository instructions, the user's scope, existing `.arf/` plans, and
relevant code and tests. Capture the baseline revision and dirty-state limits
in evidence. Do not infer implementation authority from a planning request.

Use [the versioned format](../../SPEC.md). Start with `arf template spec` and
`arf template roadmap` when available. Keep plans in the project's ordinary
`.arf/` folder; never create a dedicated branch/worktree for plan storage.

For each observable deliverable, write one spec with concrete boundaries,
input/output and failure contracts, acceptance criteria, verification steps,
source evidence, risks and fallback. State exclusions. Keep unknowns in
`context.open_questions`; do not fill gaps with invented findings. Scale the
number of specs to the work, not to a predetermined phase count.

Create a roadmap referencing those specs, with dependencies strictly earlier
in order. Capture external blockers in the relevant spec; dependencies name
other roadmap specs only. Run `arf check`. Mark documents ready only after
resolving material questions, then run `arf check --ready`. These commands check
structure, not truth: review whether each criterion has a meaningful test and
each dependency is justified. If ARF is unavailable, report validation as not
run and retain drafts rather than claiming a validated handoff.

Return the plan paths, unresolved questions, and validation results. Do not
implement or deploy the plan unless that work is also requested.
