# [v0.1.0][P0][MVP-24] Generate reviewable diffs and apply atomic version-checked replacements

<!-- camlo-mvp:0.1.0:MVP-24 -->
## Objective

Turn replace_text into a deterministic, approved and conflict-aware file transaction.

## Priority

**P0 — Blocking foundation or safety gate.** The core Code workflow must never silently overwrite existing developer changes.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-14, MVP-17, MVP-20

## Requirements

- [ ] Require existing file, exact prior version/hash and exactly one old_text occurrence before preparing/applying a replacement.
- [ ] Compute the diff in Rust, preserve supported encoding/newlines/permissions and show exact changes before approval.
- [ ] Bind approval to the specific proposal/version; recheck integrity atomically as far as platform primitives allow.
- [ ] Write via safe replacement with rollback/error handling; explicitly define single-file transaction limits and refuse unsupported atomicity.

## Acceptance criteria

- [ ] An approved unique replacement produces exactly the reviewed diff and preserves unrelated edits.
- [ ] Zero/multiple matches, concurrent file edits, changed symlink targets or rejected approval produce no mutation.
- [ ] Cancellation/failure has a documented before/after commit boundary and never leaves a truncated file.

## Required tests

- [ ] Test unique/absent/duplicate blocks, empty blocks, Unicode, CRLF/LF and existing user changes.
- [ ] Inject write/rename/permission failures and cancellation before/during/after commit.
- [ ] Race file/version/link changes against approval/application on both platforms; assert safe refusal and intact originals.

## Deliverable

Deterministic diff/patch transaction service and fault/race tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-24 -->
