# [v0.1.0][P1][MVP-08] Implement verified, resumable model management

<!-- camlo-mvp:0.1.0:MVP-08 -->
## Objective

Implement models list and models pull for the single reference GGUF artifact.

## Priority

**P1 — Essential MVP capability.** A reproducible supported model must be available before real inference is tested.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-03, MVP-04, MVP-07

## Requirements

- [ ] Use reviewed model metadata with official sources, pinned artifact revision, expected size/checksum and Apache 2.0 notices.
- [ ] Download Qwen3.5-0.8B Q4_0 explicitly, stream to a partial file, verify SHA-256 and atomically promote only complete valid files.
- [ ] Support resume, cancellation, bounded retries, disk-space errors and existing valid models; keep weights outside Git.
- [ ] models list works offline and distinguishes installed/verified/partial/corrupt state; no automatic paid-provider fallback.

## Acceptance criteria

- [ ] A verified file can be reused offline without a fresh network request.
- [ ] Corrupt/incomplete content is never listed as a usable installed model.
- [ ] An interrupted pull can resume safely and reports progress without blocking the frontend.

## Required tests

- [ ] Use a local HTTP fixture for valid bytes, Range resume, ignored Range, changed ETag/revision, redirects, 404 and truncated responses.
- [ ] Test wrong checksum, insufficient space, cancellation, concurrent pulls and an existing valid file.
- [ ] Verify no credential logging, no path traversal through metadata and no real model download in unit tests.

## Deliverable

Model registry, safe downloader and working model-management commands.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-08 -->
