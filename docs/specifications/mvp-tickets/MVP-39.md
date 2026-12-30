# [v0.1.0][P2][MVP-39] Finish English/French onboarding and contributor documentation

<!-- camlo-mvp:0.1.0:MVP-39 -->
## Objective

Let developers install, prepare offline use and complete the first safe Code workflow.

## Priority

**P2 — Required release polish after the core path.** The accessibility goal includes clear setup and an honest account of hardware limitations.

**Release:** v0.1.0

**Phase:** 7 — Release

## Dependencies

MVP-06, MVP-30, MVP-31, MVP-32, MVP-35, MVP-37, MVP-38

## Requirements

- [ ] Document Linux/Windows setup, model/runtime verification, CPU expectations, offline dependency preparation and all commands.
- [ ] Provide French and English quickstarts with matching tested examples and keyboard shortcuts.
- [ ] Explain permissions, sandbox differences, context/resource budgets, cancellation, session retention and troubleshooting.
- [ ] Publish contribution/testing instructions, ADR workflow and benchmark reproduction; clearly distinguish planned work from shipped behavior.

## Acceptance criteria

- [ ] A new contributor can follow each quickstart through doctor, chat and reviewed repair.
- [ ] Links, command flags, UI shortcuts and file paths match the released binary.
- [ ] No document describes model file size as total RAM or claims unmeasured agent reliability.

## Required tests

- [ ] Run every command example against a release candidate in clean environments.
- [ ] Review French/English parity and keyboard navigation using real TUI journeys.
- [ ] Check relative/external links, installation paths and offline instructions; retain onboarding feedback.

## Deliverable

Bilingual quickstarts, complete command reference and contributor/evaluation guides.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-39 -->
