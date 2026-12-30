# CAMLO v0.1.0 — MVP Delivery Backlog

40 implementation tickets and one delivery tracker. All are required for this release. These are specifications, not claims of implemented features.

| Priority | Meaning | Tickets |
| --- | --- | --- |
| P0 | Blocking foundation or safety gate | 21 |
| P1 | Essential MVP capability | 16 |
| P2 | Required release polish after the core path | 3 |

Priorities describe urgency, while dependencies determine execution order. P2 tickets remain mandatory before release.

[Delivery tracker](mvp-tickets/TRACKER.md) · [Target GitHub board](https://github.com/orgs/GomuDevelopers/projects/1/views/1)

| Ticket | Phase | Priority | Objective | Depends on |
| --- | --- | --- | --- | --- |
| [MVP-01](mvp-tickets/MVP-01.md) | 1 — Foundation | P0 | Bootstrap the Rust 2024 workspace and dependency boundaries | — |
| [MVP-02](mvp-tickets/MVP-02.md) | 1 — Foundation | P0 | Define versioned typed commands, actions and inference contracts | [MVP-01](mvp-tickets/MVP-01.md) |
| [MVP-03](mvp-tickets/MVP-03.md) | 1 — Foundation | P0 | Implement typed errors, TOML configuration and redacted observability | [MVP-01](mvp-tickets/MVP-01.md), [MVP-02](mvp-tickets/MVP-02.md) |
| [MVP-04](mvp-tickets/MVP-04.md) | 1 — Foundation | P1 | Define the complete CLI surface and stable exit behavior | [MVP-01](mvp-tickets/MVP-01.md), [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md) |
| [MVP-05](mvp-tickets/MVP-05.md) | 1 — Foundation | P0 | Establish Linux and Windows CI with quality and dependency gates | [MVP-01](mvp-tickets/MVP-01.md), [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md) |
| [MVP-06](mvp-tickets/MVP-06.md) | 1 — Foundation | P2 | Record the v0.1.0 specification and architecture decisions | [MVP-01](mvp-tickets/MVP-01.md), [MVP-02](mvp-tickets/MVP-02.md), [MVP-04](mvp-tickets/MVP-04.md) |
| [MVP-07](mvp-tickets/MVP-07.md) | 2 — Inference | P1 | Implement hardware discovery and camlo doctor | [MVP-03](mvp-tickets/MVP-03.md), [MVP-04](mvp-tickets/MVP-04.md) |
| [MVP-08](mvp-tickets/MVP-08.md) | 2 — Inference | P1 | Implement verified, resumable model management | [MVP-03](mvp-tickets/MVP-03.md), [MVP-04](mvp-tickets/MVP-04.md), [MVP-07](mvp-tickets/MVP-07.md) |
| [MVP-09](mvp-tickets/MVP-09.md) | 2 — Inference | P0 | Implement the inference abstraction and deterministic fake provider | [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md) |
| [MVP-10](mvp-tickets/MVP-10.md) | 2 — Inference | P0 | Supervise the local llama.cpp runtime | [MVP-07](mvp-tickets/MVP-07.md), [MVP-08](mvp-tickets/MVP-08.md), [MVP-09](mvp-tickets/MVP-09.md) |
| [MVP-11](mvp-tickets/MVP-11.md) | 2 — Inference | P0 | Implement streaming inference cancellation and resource limits | [MVP-09](mvp-tickets/MVP-09.md), [MVP-10](mvp-tickets/MVP-10.md) |
| [MVP-12](mvp-tickets/MVP-12.md) | 2 — Inference | P1 | Validate the real reference model on CPU | [MVP-08](mvp-tickets/MVP-08.md), [MVP-10](mvp-tickets/MVP-10.md), [MVP-11](mvp-tickets/MVP-11.md) |
| [MVP-13](mvp-tickets/MVP-13.md) | 3 — Harness | P0 | Implement the deterministic task state machine | [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md), [MVP-09](mvp-tickets/MVP-09.md) |
| [MVP-14](mvp-tickets/MVP-14.md) | 3 — Harness | P0 | Parse and semantically validate constrained model actions | [MVP-02](mvp-tickets/MVP-02.md), [MVP-09](mvp-tickets/MVP-09.md), [MVP-13](mvp-tickets/MVP-13.md) |
| [MVP-15](mvp-tickets/MVP-15.md) | 3 — Harness | P0 | Implement the tool registry and authorized action dispatcher | [MVP-13](mvp-tickets/MVP-13.md), [MVP-14](mvp-tickets/MVP-14.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-17](mvp-tickets/MVP-17.md) |
| [MVP-16](mvp-tickets/MVP-16.md) | 3 — Harness | P0 | Enforce token, time, operation and resource budgets | [MVP-03](mvp-tickets/MVP-03.md), [MVP-09](mvp-tickets/MVP-09.md), [MVP-13](mvp-tickets/MVP-13.md) |
| [MVP-17](mvp-tickets/MVP-17.md) | 3 — Harness | P0 | Implement scoped permissions and durable approval decisions | [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md), [MVP-13](mvp-tickets/MVP-13.md) |
| [MVP-18](mvp-tickets/MVP-18.md) | 3 — Harness | P0 | Implement bounded recovery and honest task outcomes | [MVP-13](mvp-tickets/MVP-13.md), [MVP-14](mvp-tickets/MVP-14.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-17](mvp-tickets/MVP-17.md) |
| [MVP-19](mvp-tickets/MVP-19.md) | 3 — Harness | P1 | Persist sessions and an ordered SQLite event journal | [MVP-03](mvp-tickets/MVP-03.md), [MVP-13](mvp-tickets/MVP-13.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-18](mvp-tickets/MVP-18.md) |
| [MVP-20](mvp-tickets/MVP-20.md) | 4 — Code Agent | P0 | Implement workspace discovery and protected file reads | [MVP-03](mvp-tickets/MVP-03.md), [MVP-17](mvp-tickets/MVP-17.md) |
| [MVP-21](mvp-tickets/MVP-21.md) | 4 — Code Agent | P1 | Build bounded repository search and syntax-aware context | [MVP-09](mvp-tickets/MVP-09.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-20](mvp-tickets/MVP-20.md) |
| [MVP-22](mvp-tickets/MVP-22.md) | 4 — Code Agent | P1 | Implement incremental SQLite FTS5 repository indexing | [MVP-19](mvp-tickets/MVP-19.md), [MVP-20](mvp-tickets/MVP-20.md), [MVP-21](mvp-tickets/MVP-21.md) |
| [MVP-23](mvp-tickets/MVP-23.md) | 4 — Code Agent | P2 | Add optional LSP code intelligence with safe fallback | [MVP-17](mvp-tickets/MVP-17.md), [MVP-20](mvp-tickets/MVP-20.md), [MVP-21](mvp-tickets/MVP-21.md), [MVP-25](mvp-tickets/MVP-25.md) |
| [MVP-24](mvp-tickets/MVP-24.md) | 4 — Code Agent | P0 | Generate reviewable diffs and apply atomic version-checked replacements | [MVP-14](mvp-tickets/MVP-14.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-20](mvp-tickets/MVP-20.md) |
| [MVP-25](mvp-tickets/MVP-25.md) | 4 — Code Agent | P0 | Enforce Linux and Windows subprocess isolation | [MVP-03](mvp-tickets/MVP-03.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-20](mvp-tickets/MVP-20.md) |
| [MVP-26](mvp-tickets/MVP-26.md) | 4 — Code Agent | P0 | Run controlled Git, compiler, test and linter validation | [MVP-15](mvp-tickets/MVP-15.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-20](mvp-tickets/MVP-20.md), [MVP-25](mvp-tickets/MVP-25.md) |
| [MVP-27](mvp-tickets/MVP-27.md) | 4 — Code Agent | P1 | Deliver the CAMLO Code workflow and noninteractive task runner | [MVP-11](mvp-tickets/MVP-11.md), [MVP-13](mvp-tickets/MVP-13.md), [MVP-15](mvp-tickets/MVP-15.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-18](mvp-tickets/MVP-18.md), [MVP-19](mvp-tickets/MVP-19.md), [MVP-21](mvp-tickets/MVP-21.md), [MVP-22](mvp-tickets/MVP-22.md), [MVP-24](mvp-tickets/MVP-24.md), [MVP-25](mvp-tickets/MVP-25.md), [MVP-26](mvp-tickets/MVP-26.md) |
| [MVP-28](mvp-tickets/MVP-28.md) | 4 — Code Agent | P1 | Deliver bilingual local chat and code explanations | [MVP-04](mvp-tickets/MVP-04.md), [MVP-11](mvp-tickets/MVP-11.md), [MVP-19](mvp-tickets/MVP-19.md), [MVP-21](mvp-tickets/MVP-21.md) |
| [MVP-29](mvp-tickets/MVP-29.md) | 5 — Terminal UI | P1 | Build the asynchronous Ratatui/Crossterm application shell | [MVP-04](mvp-tickets/MVP-04.md), [MVP-09](mvp-tickets/MVP-09.md), [MVP-13](mvp-tickets/MVP-13.md), [MVP-19](mvp-tickets/MVP-19.md) |
| [MVP-30](mvp-tickets/MVP-30.md) | 5 — Terminal UI | P1 | Implement keyboard-first streamed conversations and task views | [MVP-28](mvp-tickets/MVP-28.md), [MVP-29](mvp-tickets/MVP-29.md) |
| [MVP-31](mvp-tickets/MVP-31.md) | 5 — Terminal UI | P0 | Implement diff review and explicit TUI permission decisions | [MVP-17](mvp-tickets/MVP-17.md), [MVP-24](mvp-tickets/MVP-24.md), [MVP-27](mvp-tickets/MVP-27.md), [MVP-29](mvp-tickets/MVP-29.md) |
| [MVP-32](mvp-tickets/MVP-32.md) | 5 — Terminal UI | P1 | Expose resource telemetry and immediate Stop controls | [MVP-07](mvp-tickets/MVP-07.md), [MVP-11](mvp-tickets/MVP-11.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-25](mvp-tickets/MVP-25.md), [MVP-29](mvp-tickets/MVP-29.md) |
| [MVP-33](mvp-tickets/MVP-33.md) | 6 — Evaluation | P1 | Create reproducible development tasks and acceptance fixtures | [MVP-06](mvp-tickets/MVP-06.md), [MVP-20](mvp-tickets/MVP-20.md), [MVP-24](mvp-tickets/MVP-24.md), [MVP-26](mvp-tickets/MVP-26.md) |
| [MVP-34](mvp-tickets/MVP-34.md) | 6 — Evaluation | P1 | Implement camlo bench and complete metric reporting | [MVP-04](mvp-tickets/MVP-04.md), [MVP-12](mvp-tickets/MVP-12.md), [MVP-19](mvp-tickets/MVP-19.md), [MVP-27](mvp-tickets/MVP-27.md), [MVP-33](mvp-tickets/MVP-33.md) |
| [MVP-35](mvp-tickets/MVP-35.md) | 6 — Evaluation | P1 | Publish measured CPU reference results and quality tradeoffs | [MVP-12](mvp-tickets/MVP-12.md), [MVP-33](mvp-tickets/MVP-33.md), [MVP-34](mvp-tickets/MVP-34.md) |
| [MVP-36](mvp-tickets/MVP-36.md) | 6 — Evaluation | P0 | Complete generative harness and adversarial safety regressions | [MVP-13](mvp-tickets/MVP-13.md), [MVP-14](mvp-tickets/MVP-14.md), [MVP-15](mvp-tickets/MVP-15.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-18](mvp-tickets/MVP-18.md), [MVP-19](mvp-tickets/MVP-19.md), [MVP-24](mvp-tickets/MVP-24.md), [MVP-25](mvp-tickets/MVP-25.md), [MVP-26](mvp-tickets/MVP-26.md), [MVP-27](mvp-tickets/MVP-27.md) |
| [MVP-37](mvp-tickets/MVP-37.md) | 7 — Release | P0 | Verify complete CLI/TUI journeys offline on Linux and Windows | [MVP-04](mvp-tickets/MVP-04.md), [MVP-07](mvp-tickets/MVP-07.md), [MVP-08](mvp-tickets/MVP-08.md), [MVP-12](mvp-tickets/MVP-12.md), [MVP-23](mvp-tickets/MVP-23.md), [MVP-27](mvp-tickets/MVP-27.md), [MVP-28](mvp-tickets/MVP-28.md), [MVP-30](mvp-tickets/MVP-30.md), [MVP-31](mvp-tickets/MVP-31.md), [MVP-32](mvp-tickets/MVP-32.md), [MVP-34](mvp-tickets/MVP-34.md), [MVP-36](mvp-tickets/MVP-36.md) |
| [MVP-38](mvp-tickets/MVP-38.md) | 7 — Release | P1 | Package reproducible Linux and Windows release artifacts | [MVP-05](mvp-tickets/MVP-05.md), [MVP-07](mvp-tickets/MVP-07.md), [MVP-10](mvp-tickets/MVP-10.md), [MVP-37](mvp-tickets/MVP-37.md) |
| [MVP-39](mvp-tickets/MVP-39.md) | 7 — Release | P2 | Finish English/French onboarding and contributor documentation | [MVP-06](mvp-tickets/MVP-06.md), [MVP-30](mvp-tickets/MVP-30.md), [MVP-31](mvp-tickets/MVP-31.md), [MVP-32](mvp-tickets/MVP-32.md), [MVP-35](mvp-tickets/MVP-35.md), [MVP-37](mvp-tickets/MVP-37.md), [MVP-38](mvp-tickets/MVP-38.md) |
| [MVP-40](mvp-tickets/MVP-40.md) | 7 — Release | P0 | Close the v0.1.0 release gate with licenses and evidence | [MVP-01](mvp-tickets/MVP-01.md), [MVP-02](mvp-tickets/MVP-02.md), [MVP-03](mvp-tickets/MVP-03.md), [MVP-04](mvp-tickets/MVP-04.md), [MVP-05](mvp-tickets/MVP-05.md), [MVP-06](mvp-tickets/MVP-06.md), [MVP-07](mvp-tickets/MVP-07.md), [MVP-08](mvp-tickets/MVP-08.md), [MVP-09](mvp-tickets/MVP-09.md), [MVP-10](mvp-tickets/MVP-10.md), [MVP-11](mvp-tickets/MVP-11.md), [MVP-12](mvp-tickets/MVP-12.md), [MVP-13](mvp-tickets/MVP-13.md), [MVP-14](mvp-tickets/MVP-14.md), [MVP-15](mvp-tickets/MVP-15.md), [MVP-16](mvp-tickets/MVP-16.md), [MVP-17](mvp-tickets/MVP-17.md), [MVP-18](mvp-tickets/MVP-18.md), [MVP-19](mvp-tickets/MVP-19.md), [MVP-20](mvp-tickets/MVP-20.md), [MVP-21](mvp-tickets/MVP-21.md), [MVP-22](mvp-tickets/MVP-22.md), [MVP-23](mvp-tickets/MVP-23.md), [MVP-24](mvp-tickets/MVP-24.md), [MVP-25](mvp-tickets/MVP-25.md), [MVP-26](mvp-tickets/MVP-26.md), [MVP-27](mvp-tickets/MVP-27.md), [MVP-28](mvp-tickets/MVP-28.md), [MVP-29](mvp-tickets/MVP-29.md), [MVP-30](mvp-tickets/MVP-30.md), [MVP-31](mvp-tickets/MVP-31.md), [MVP-32](mvp-tickets/MVP-32.md), [MVP-33](mvp-tickets/MVP-33.md), [MVP-34](mvp-tickets/MVP-34.md), [MVP-35](mvp-tickets/MVP-35.md), [MVP-36](mvp-tickets/MVP-36.md), [MVP-37](mvp-tickets/MVP-37.md), [MVP-38](mvp-tickets/MVP-38.md), [MVP-39](mvp-tickets/MVP-39.md) |

## Coverage

| Requested area | Primary tickets |
| --- | --- |
| Runtime and model lifecycle | MVP-07–12 |
| Twelve harness components | MVP-02–03, MVP-09, MVP-13–20, MVP-24, MVP-26 |
| Code context, index and optional LSP | MVP-20–23 |
| Approved code repair and validation | MVP-24–27 |
| All eight CLI commands | MVP-04, MVP-07–08, MVP-27–29, MVP-34 |
| Native terminal UX and keyboard controls | MVP-29–32 |
| Bilingual and offline workflows | MVP-12, MVP-28, MVP-35, MVP-37, MVP-39 |
| Scientific evaluation and CPU/RAM evidence | MVP-33–35 |
| Unit, integration, generative and adversarial tests | All tickets; cross-component gate MVP-36 |
| CI, packages, licenses and release | MVP-05–06, MVP-37–40 |

## Publishing and verification

The managed publisher creates or updates only its own marked issue regions, preserves external notes/assignees/state/extra labels, links actual dependency issue numbers, and reads every issue back to verify its title, body, priority and phase labels. A workflow run performs publication with the repository token.

```bash
python3 scripts/publish_mvp_backlog.py --render
python3 -m unittest discover -s tests/automation -v
# Requires a GitHub token with repository Issues write permission:
python3 scripts/publish_mvp_backlog.py --publish --sync-project
```

Set GITHUB_TOKEN for issue publication. Organization Projects may require a separate CAMLO_PROJECTS_TOKEN with access to the target organization project and repository. The workflow can use that repository secret when configured; it never prints tokens. Project failures are reported separately from verified issue publication. Existing project fields and statuses are preserved; Priority is set only when a matching existing single-select option is available.

Source: [ticket manifest](mvp-v0.1.0-tickets.json). Re-render after changing it.
