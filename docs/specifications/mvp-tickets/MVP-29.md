# [v0.1.0][P1][MVP-29] Build the asynchronous Ratatui/Crossterm application shell

<!-- camlo-mvp:0.1.0:MVP-29 -->
## Objective

Implement the presentation/application separation and a responsive event-driven TUI.

## Priority

**P1 — Essential MVP capability.** The default camlo entry point needs a reliable native terminal lifecycle.

**Release:** v0.1.0

**Phase:** 5 — Terminal UI

## Dependencies

MVP-04, MVP-09, MVP-13, MVP-19

## Requirements

- [ ] Use Ratatui and Crossterm with independent terminal-input, application-event and render handling.
- [ ] Use bounded event queues, background I/O and CancellationToken; no model/storage/process work on the render thread.
- [ ] Restore raw mode, cursor and alternate screen on normal exit, errors, panic handling and supported signals.
- [ ] Launch from camlo with no subcommand; distinguish unsupported/non-TTY environments and handle terminal resize.

## Acceptance criteria

- [ ] The TUI remains responsive while the provider or storage is slow.
- [ ] Terminal state is restored after all supported exit paths.
- [ ] Frontend state derives from typed application events and does not import concrete inference transport.

## Required tests

- [ ] Use Ratatui TestBackend snapshots for empty, loading, error and resized screens.
- [ ] Use pseudo-terminal/integration tests for startup, exit, Ctrl-C and terminal restoration.
- [ ] Saturate event queues with fake streams and measure render/input responsiveness against a documented target.

## Deliverable

Native TUI shell, event pump and terminal lifecycle tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-29 -->
