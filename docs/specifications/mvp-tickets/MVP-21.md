# [v0.1.0][P1][MVP-21] Build bounded repository search and syntax-aware context

<!-- camlo-mvp:0.1.0:MVP-21 -->
## Objective

Select useful source context through Ripgrep and Tree-sitter.

## Priority

**P1 — Essential MVP capability.** The 4K context budget requires relevant snippets instead of whole-repository prompts.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-09, MVP-16, MVP-20

## Requirements

- [ ] Search with explicit result/file/time limits and workspace/ignore policy; avoid shell interpolation.
- [ ] Parse initial documented languages with versioned Tree-sitter grammars and extract named structures with source ranges.
- [ ] Rank and deduplicate snippets, reserve prompt/output tokens and expose truncation/provenance.
- [ ] Degrade to bounded text search when parsing is unsupported or source is incomplete.

## Acceptance criteria

- [ ] Fixed fixtures return the expected relevant function without loading the whole repository into the prompt.
- [ ] Assembled context remains within the admitted model budget.
- [ ] Ignored/excluded files and stale snippets cannot be silently injected.

## Required tests

- [ ] Test relevant/irrelevant files, repeated symbols, malformed syntax and unsupported languages.
- [ ] Test Unicode, generated/vendor exclusions, huge search output and hostile path/query characters.
- [ ] Measure context size with the actual tokenizer/template and verify deterministic truncation on fixtures.

## Deliverable

Ripgrep/Tree-sitter context pipeline and relevance fixtures.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-21 -->
