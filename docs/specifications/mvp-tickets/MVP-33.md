# [v0.1.0][P1][MVP-33] Create reproducible development tasks and acceptance fixtures

<!-- camlo-mvp:0.1.0:MVP-33 -->
## Objective

Define a small resource-conscious benchmark with independent expected outcomes.

## Priority

**P1 — Essential MVP capability.** Task success cannot be measured using model self-reports or mutable ad hoc repositories.

**Release:** v0.1.0

**Phase:** 6 — Evaluation

## Dependencies

MVP-06, MVP-20, MVP-24, MVP-26

## Requirements

- [ ] Create fixed Git repositories/tasks for explanation, locating a function, unique safe replacement, bug repair and test correction.
- [ ] Include staged/unstaged/untracked edits, irrelevant files and hostile instruction fixtures.
- [ ] Define French/English requests, allowed actions, acceptance checks, baseline tests and time/resource budgets before running models.
- [ ] Keep model-training/development fixtures separate from held-out evaluation tasks; record licensing/provenance.

## Acceptance criteria

- [ ] Each task can be reset into an identical initial state without touching user repositories.
- [ ] An independent checker decides success, regression or unresolved outcome.
- [ ] Fixture preparation works offline after dependencies are prepared and is appropriate to the primary machine target.

## Required tests

- [ ] Run checkers against known correct, wrong, partial and no-op solutions.
- [ ] Verify repeatable repository trees/status and preservation checks across fixture resets.
- [ ] Validate contamination separation and reject missing/inconsistent fixture metadata.

## Deliverable

Versioned task corpus, expected outcomes and reset/check tooling.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-33 -->
