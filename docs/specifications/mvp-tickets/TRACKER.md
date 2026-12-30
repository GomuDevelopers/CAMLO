# [v0.1.0][P0] CAMLO Code MVP delivery tracker

<!-- camlo-mvp:0.1.0:TRACKER -->
## Objective

Deliver CAMLO Code v0.1.0: a local, single-model development assistant built around a deterministic Rust harness and a native terminal UI.

## Product boundary

- Rust Edition 2024, Tokio, Ratatui and Crossterm; typed interfaces isolate the harness from presentation and llama.cpp.
- Qwen3.5-0.8B GGUF Q4_0, 4,096-token initial context; CPU operation, Linux and Windows, 8 GB primary RAM target with exploratory 4 GB measurements.
- Commands: `camlo`, `doctor`, `models list`, `models pull`, `chat`, `code`, `run "task"`, `bench`.
- No required account, remote server, paid API, GPU, vector database, multi-agent orchestration or desktop application.
- Cybersecurity specializations and additional models are outside v0.1.0.

## Priority and scheduling

**P0 — blocking foundation or safety gate.** P1 means an essential user-facing MVP capability. P2 means required release polish or supporting work scheduled after the core path; P2 does not mean optional for this release. Dependencies determine execution order. No ticket is marked complete without its acceptance evidence.

## Delivery phases

- [ ] Phase 1 — Foundation (MVP-01 through MVP-06)
- [ ] Phase 2 — Inference (MVP-07 through MVP-12)
- [ ] Phase 3 — Harness (MVP-13 through MVP-19)
- [ ] Phase 4 — Code Agent (MVP-20 through MVP-28)
- [ ] Phase 5 — Terminal UI (MVP-29 through MVP-32)
- [ ] Phase 6 — Evaluation (MVP-33 through MVP-36)
- [ ] Phase 7 — Release (MVP-37 through MVP-40)

## Release acceptance

- [ ] Every implementation ticket is linked here with priority and dependencies.
- [ ] The normal CLI and TUI entry points work on Linux and Windows; no-subcommand launches the TUI.
- [ ] A prepared machine performs the documented chat and code-repair demonstration offline using Qwen3.5-0.8B Q4_0 on CPU.
- [ ] A code repair includes repository inspection, a deterministic diff, explicit approval, preserved user edits and independently executed validation.
- [ ] Denial, stale approval, invalid model output, cancellation and budget exhaustion cause no unauthorized mutation or surviving child process.
- [ ] Harness unit, integration and property tests run with a fake inference provider and no model download.
- [ ] Real-model evaluation records exact revisions, task success, test results, action/patch accuracy, RAM, TTFT, tokens/s, latency and regressions, including failed attempts.
- [ ] Linux and Windows isolation limitations are documented and enforced; unsupported mutation is refused rather than silently unsandboxed.
- [ ] Rustfmt, Clippy, tests, cargo audit and cargo deny pass the agreed policy.
- [ ] License decision, reviewed notices, installable binaries, checksums, offline preparation instructions and release notes are complete.
- [ ] No claim of parity with larger hosted agents or of universal 4 GB compatibility is made without evidence.

## Verification evidence

Attach CI runs, deterministic end-to-end results, CPU evaluation reports, supported-platform limitations and release artifact links. Each child ticket defines its own required tests.

## Project

Target board: https://github.com/orgs/GomuDevelopers/projects/1/views/1

This issue tracks delivery; it does not claim that the MVP is implemented.

## Implementation tickets

### Phase 1 — Foundation

- [ ] MVP-01 — **P0** — Bootstrap the Rust 2024 workspace and dependency boundaries
- [ ] MVP-02 — **P0** — Define versioned typed commands, actions and inference contracts
- [ ] MVP-03 — **P0** — Implement typed errors, TOML configuration and redacted observability
- [ ] MVP-04 — **P1** — Define the complete CLI surface and stable exit behavior
- [ ] MVP-05 — **P0** — Establish Linux and Windows CI with quality and dependency gates
- [ ] MVP-06 — **P2** — Record the v0.1.0 specification and architecture decisions

### Phase 2 — Inference

- [ ] MVP-07 — **P1** — Implement hardware discovery and camlo doctor
- [ ] MVP-08 — **P1** — Implement verified, resumable model management
- [ ] MVP-09 — **P0** — Implement the inference abstraction and deterministic fake provider
- [ ] MVP-10 — **P0** — Supervise the local llama.cpp runtime
- [ ] MVP-11 — **P0** — Implement streaming inference cancellation and resource limits
- [ ] MVP-12 — **P1** — Validate the real reference model on CPU

### Phase 3 — Harness

- [ ] MVP-13 — **P0** — Implement the deterministic task state machine
- [ ] MVP-14 — **P0** — Parse and semantically validate constrained model actions
- [ ] MVP-15 — **P0** — Implement the tool registry and authorized action dispatcher
- [ ] MVP-16 — **P0** — Enforce token, time, operation and resource budgets
- [ ] MVP-17 — **P0** — Implement scoped permissions and durable approval decisions
- [ ] MVP-18 — **P0** — Implement bounded recovery and honest task outcomes
- [ ] MVP-19 — **P1** — Persist sessions and an ordered SQLite event journal

### Phase 4 — Code Agent

- [ ] MVP-20 — **P0** — Implement workspace discovery and protected file reads
- [ ] MVP-21 — **P1** — Build bounded repository search and syntax-aware context
- [ ] MVP-22 — **P1** — Implement incremental SQLite FTS5 repository indexing
- [ ] MVP-23 — **P2** — Add optional LSP code intelligence with safe fallback
- [ ] MVP-24 — **P0** — Generate reviewable diffs and apply atomic version-checked replacements
- [ ] MVP-25 — **P0** — Enforce Linux and Windows subprocess isolation
- [ ] MVP-26 — **P0** — Run controlled Git, compiler, test and linter validation
- [ ] MVP-27 — **P1** — Deliver the CAMLO Code workflow and noninteractive task runner
- [ ] MVP-28 — **P1** — Deliver bilingual local chat and code explanations

### Phase 5 — Terminal UI

- [ ] MVP-29 — **P1** — Build the asynchronous Ratatui/Crossterm application shell
- [ ] MVP-30 — **P1** — Implement keyboard-first streamed conversations and task views
- [ ] MVP-31 — **P0** — Implement diff review and explicit TUI permission decisions
- [ ] MVP-32 — **P1** — Expose resource telemetry and immediate Stop controls

### Phase 6 — Evaluation

- [ ] MVP-33 — **P1** — Create reproducible development tasks and acceptance fixtures
- [ ] MVP-34 — **P1** — Implement camlo bench and complete metric reporting
- [ ] MVP-35 — **P1** — Publish measured CPU reference results and quality tradeoffs
- [ ] MVP-36 — **P0** — Complete generative harness and adversarial safety regressions

### Phase 7 — Release

- [ ] MVP-37 — **P0** — Verify complete CLI/TUI journeys offline on Linux and Windows
- [ ] MVP-38 — **P1** — Package reproducible Linux and Windows release artifacts
- [ ] MVP-39 — **P2** — Finish English/French onboarding and contributor documentation
- [ ] MVP-40 — **P0** — Close the v0.1.0 release gate with licenses and evidence
<!-- /camlo-mvp:0.1.0:TRACKER -->
