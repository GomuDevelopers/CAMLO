# [v0.1.0][P1][MVP-30] Implement keyboard-first streamed conversations and task views

<!-- camlo-mvp:0.1.0:MVP-30 -->
## Objective

Provide clear conversation, workspace/model headers and task progress without decorative clutter.

## Priority

**P1 — Essential MVP capability.** Streaming responses and full keyboard navigation are central to the requested professional interface.

**Release:** v0.1.0

**Phase:** 5 — Terminal UI

## Dependencies

MVP-28, MVP-29

## Requirements

- [ ] Display workspace path/branch, model/quantization/device, mode and live task state.
- [ ] Support multiline input, submit, scrolling, focus navigation, help and visible keyboard shortcuts.
- [ ] Render streamed text incrementally with Unicode/line wrapping and bounded history.
- [ ] Preserve draft input and stable scrolling during progress updates; offer understandable empty/error/offline states.

## Acceptance criteria

- [ ] All user actions are reachable without a mouse.
- [ ] French/English text, long paths and small terminals remain usable without layout crashes.
- [ ] Visible workspace/model/device data comes from the current session rather than illustrative values.

## Required tests

- [ ] Snapshot narrow/wide/short terminals, Unicode, long responses, errors and empty sessions.
- [ ] Replay keyboard sequences for input, history, focus, scroll and submission.
- [ ] Stream large fake responses while navigating and verify bounded retained history and stable selection.

## Deliverable

Conversation/task UI and keyboard interaction specification.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-30 -->
