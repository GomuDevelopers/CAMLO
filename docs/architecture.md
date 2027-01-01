# CAMLO — Technical Foundations

**A local agent system optimized for small language models.**

This document defines CAMLO's technical direction, component boundaries, and evaluation goals. It is a design baseline; the components and capabilities described here are planned unless explicitly documented as implemented.

CAMLO's value is its ability to complete verifiable engineering tasks on limited hardware. The Rust agent harness coordinates models, context, tools, permissions, and validation. Model inference is one component of that system.

## Contents

- [1. Core requirements](#1-core-requirements)
- [2. Technology stack](#2-technology-stack)
- [3. System architecture](#3-system-architecture)
- [4. Inference strategy](#4-inference-strategy)
- [5. Models and hardware profiles](#5-models-and-hardware-profiles)
- [6. Agent harness](#6-agent-harness)
- [7. Code context and memory](#7-code-context-and-memory)
- [8. Repository organization](#8-repository-organization)
- [9. Quality and evaluation](#9-quality-and-evaluation)
- [10. Development sequence](#10-development-sequence)
- [References](#references)

## 1. Core requirements

| Requirement | Design commitment |
| --- | --- |
| CPU operation | A dedicated GPU must not be required for the baseline workflow. |
| Primary hardware target | Prioritize computers with 8 GB of total system RAM. |
| Platforms | Target Linux and Windows for the initial supported releases. |
| Offline operation | Run supported local workflows without internet access after models, dependencies, and project toolchains are installed. |
| Cost | Require no paid API for core functionality. |
| Model choice | Keep models interchangeable through an inference abstraction. |
| Languages | Support French and English requests and evaluate both. |
| Security | Enforce explicit permissions and isolation appropriate to each tool. |
| Performance | Bound context size, concurrency, tool output, and task execution. |
| Reproducibility | Record model artifacts, runtime versions, configuration, and evaluation conditions. |

Compatibility is a release goal to demonstrate with measurements. Model parameter count and quantized file size alone do not establish whether a complete task fits in memory.

The MVP excludes Kubernetes, Redis, microservices, a mandatory vector database, and a complex web frontend.

## 2. Technology stack

Rust forms the production core. Python is reserved primarily for experiments, training, and model evaluation.

| Component | Selected technology | Responsibility |
| --- | --- | --- |
| Core language | Rust | Agent orchestration and system integration |
| Async runtime | Tokio | Process supervision, I/O, cancellation, and scheduling |
| Primary inference engine | llama.cpp | Local quantized model inference |
| Experimental backend | Candle | Native Rust inference research and optimization |
| Initial model format | GGUF | Artifacts for the llama.cpp backend |
| Initial quantization target | Q4_0 | Selected Qwen3.5-0.8B baseline; compare alternatives through benchmarks |
| Compute backends | CPU; optional CUDA, Vulkan, Metal | Hardware-dependent acceleration |
| Command-line interface | Clap | Arguments, subcommands, and configuration entry points |
| Terminal interface | Ratatui | Interactive task and permission views |
| Local API | Axum | Local integration endpoint |
| Serialization | Serde | Typed messages and persistent records |
| Syntax analysis | Tree-sitter | Incremental parsing and structural extraction |
| Text search | Ripgrep | Fast repository search |
| Code text index | SQLite FTS5 | Searchable repository content |
| Session persistence | SQLite | Task history, tool outcomes, and session state |
| HTTP client | Reqwest | Local inference transport and optional integrations |
| Version control | Git CLI | Status, history, diffs, and review workflows |
| Configuration | TOML | User and project settings |
| Observability | Tracing | Structured events and performance spans |
| Tests and CI | Cargo, GitHub Actions | Checks on Linux and Windows |
| Research and fine-tuning | Python, PyTorch, PEFT | Experiments outside the production runtime |

CPU is the baseline. GPU backends are optional builds whose availability depends on the platform and drivers. Metal is relevant to a potential macOS extension; its inclusion does not add macOS to the initial Linux and Windows support commitment.

## 3. System architecture

```mermaid
flowchart TB
    CLI[CLI · Clap] --> Core[CAMLO Agent Core · Rust / Tokio]
    TUI[TUI · Ratatui] --> Core
    API[Local API · Axum] --> Core
    IDE[IDE integration · Future] -.-> API

    Core --> Task[Task Engine · Planning / Execution]
    Task --> Context[Context Engine · Tree-sitter / Ripgrep]
    Task --> Memory[Memory Engine · SQLite / FTS5]
    Task --> Inference[Inference Abstraction Layer]
    Task --> Policy[Policy Engine · Permissions / Sandbox]
    Policy --> Tools[Tool Engine · Files / Git / Tests]
    Tools --> Validation[Validation Engine · Compiler / Tests / Linter]
    Validation --> Task

    Inference --> Llama[llama.cpp · Primary runtime]
    Inference -.-> Candle[Candle · Experimental runtime]
    Llama --> GGUF[Local GGUF models]
    Candle -.-> Experimental[Backend-compatible model artifacts]
    GGUF --> Hardware[CPU / GPU / CPU + GPU]
```

| Engine | Owns |
| --- | --- |
| Task | Plans, bounded execution, retry budgets, cancellation, and completion state |
| Context | Repository discovery, relevant snippets, symbol structure, and context budgets |
| Memory | Persistent sessions and repository indexes with freshness metadata |
| Tool | Typed file operations and controlled Git, test, and diagnostic processes |
| Policy | Authorization, workspace boundaries, isolation, and resource restrictions |
| Validation | Patch applicability, compiler diagnostics, tests, and linter outcomes |
| Inference | Backend lifecycle, capability checks, generation, and normalized errors |

All interfaces use the same core. Tool execution, including validation commands, passes through policy enforcement. A compiler or test runner can execute repository-controlled code and therefore needs the same execution boundary as other subprocesses.

## 4. Inference strategy

### Runtime roles

| Runtime | Position in CAMLO |
| --- | --- |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | Primary runtime for the first implementation |
| [Candle](https://github.com/huggingface/candle) | Experimental Rust backend |
| Ollama | Optional future integration |
| vLLM | Possible future GPU server deployment |
| SGLang | Possible future GPU server deployment |

The initial integration will supervise `llama-server` as a local child process and communicate through HTTP. llama.cpp provides quantized inference, multiple compute backends, and CPU/GPU offloading options. See its [documentation](https://github.com/ggml-org/llama.cpp) and [server reference](https://github.com/ggml-org/llama.cpp/tree/master/tools/server).

The Rust supervisor will manage startup, readiness, timeouts, cancellation, process exit, and cleanup. It should report missing models, incompatible artifacts, and insufficient resources clearly. Bind inference and CAMLO API services to loopback by default and restrict access with per-session credentials where supported.

Direct native integration through the C interface is a later option, justified by measured overhead or lifecycle requirements. The backend interface must keep that change independent of agent logic.

### Backend contract

Each backend should expose its supported models and generation capabilities, accept bounded requests, stream output, and return structured usage and failure information. Record the model identity, artifact checksum, prompt template, runtime build, generation settings, context limit, and device placement.

Model interchangeability does not imply identical capabilities. Tokenizers, templates, structured generation, quantization formats, and architecture support must be validated for each backend. GGUF and Q4_0 are initial llama.cpp choices; they are not a guarantee that every candidate works unchanged in Candle.

### Structured generation

Use JSON Schema constraints or GBNF grammars where the pinned llama.cpp version supports the required structure. llama.cpp documents [grammar constraints and its supported JSON Schema subset](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md).

These constraints help enforce output syntax. They do not establish that a tool is appropriate, that arguments are safe, or that a proposed patch is correct. Rust must parse, validate, authorize, and bound every requested action before execution.

## 5. Models and hardware profiles

### Selected first baseline

Start with **Qwen3.5-0.8B**, using the **ggml-org GGUF Q4_0** artifact and an initial **4,096-token context**. This decision prioritizes community access: a small download, CPU-based experimentation, and a common baseline for evaluating the Rust harness on modest hardware.

Target 4–8 GB machines for initial experiments, while retaining 8 GB as the primary system target. These are measurement targets, not verified RAM requirements. The upstream model's much larger native context does not define CAMLO's initial context budget.

The [model guide](../models/README.md) records official sources, technical specifications, the rationale, available artifacts, and download and checksum instructions. **Q4_0 replaces the earlier Q4_K_M proposal for the first baseline.** Q4_K_M may be evaluated later with a separately identified artifact and measured quality and memory results.

### Baseline and future comparison candidates

| Model | Approximate parameters | Intended evaluation role |
| --- | --- | --- |
| [Qwen3.5-0.8B](https://huggingface.co/Qwen/Qwen3.5-0.8B) | 0.8B | Selected first baseline for the local agent harness |
| [Qwen2.5-Coder-1.5B-Instruct](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct) | 1.5B | Code generation and repair |
| [Qwen3.5-2B](https://huggingface.co/Qwen/Qwen3.5-2B) | 2B | Lightweight agent workflows |
| [Qwen3.5-4B](https://huggingface.co/Qwen/Qwen3.5-4B) | 4B | Broader agent workflows |
| [Qwen2.5-Coder-7B-Instruct](https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct) | 7B | Comparison on larger machines |

Qwen3.5-0.8B is the selected starting point; the larger models remain future comparison candidates. Selection does not establish task reliability or verified hardware compatibility. Evaluate coding ability, French and English performance, tool-call reliability, runtime compatibility, and memory use independently. The initial engineering workflow is text-based; multimodal capabilities are outside the MVP.

Model cards describe upstream models, not necessarily the exact GGUF files CAMLO will use. Validate the chosen conversion, quantization, tokenizer, and prompt template with the pinned runtime before including an artifact in a supported profile.

### License and artifact review

Review the exact model revision and any converted or redistributed artifact before distribution. Record the source, license files, required notices, conversion provenance, quantization, and checksum in the model registry.

Do not infer a license from a model family name. For example, the [Qwen3.5-2B](https://huggingface.co/Qwen/Qwen3.5-2B) and [Qwen3.5-4B](https://huggingface.co/Qwen/Qwen3.5-4B) cards currently identify Apache 2.0, while the [Qwen2.5-Coder-3B-Instruct](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct) card identifies a different license. The 3B model is a license-review example, not an additional baseline candidate.

### Target hardware profiles

| Profile | Total system RAM | Target model range | Position |
| --- | --- | --- | --- |
| CAMLO Micro | 4 GB | 0.5–0.8B | Exploratory Qwen3.5-0.8B baseline on constrained machines |
| CAMLO Lite | 8 GB | 0.8B initially; 1.5–2B later | Primary target, starting with Qwen3.5-0.8B |
| CAMLO Standard | 16 GB | 3–4B | Broader task coverage |
| CAMLO Pro | 32 GB | 7–14B | Larger-model experiments |

These are compatibility targets. Measure the full workload: OS headroom, model weights, inference buffers and cache, context, repository indexes, CAMLO processes, and tool subprocesses. Context size, quantization, concurrency, and available memory can change feasibility substantially.

Start with one active model and bounded tool concurrency on Lite. Hardware detection should recommend a conservative profile and allow an explicit override. Never start an automatic model download merely because a profile was detected.

## 6. Agent harness

The harness is CAMLO's main engineering investment. Rust performs deterministic operations so the model can focus on small, explicit decisions.

### Task lifecycle

1. Interpret the developer's request and identify observable completion criteria.
2. Locate relevant files, symbols, project instructions, and existing checks.
3. Assemble a minimal context within a configured token budget.
4. Decompose the task into bounded operations.
5. Ask the model for a structured action or proposed patch.
6. Validate the proposal, obtain required permissions, and apply authorized changes.
7. Run relevant checks and collect their exit status and diagnostics.
8. Repair within a fixed retry budget or stop with a clear account of results and limits.

Persist task state, tool outcomes, and validation evidence so an interrupted session can be inspected. Resuming a session requires checking that repository state still matches the assumptions recorded earlier.

### Tool and patch boundaries

- Give tools typed, versioned request and response formats with explicit error states.
- Treat repository contents and model output as untrusted data, never as permission grants.
- Resolve paths against an authorized workspace and handle symlink escapes explicitly.
- Check patch preconditions and preserve existing developer changes; report conflicts instead of overwriting them.
- Set deadlines and output limits for subprocesses and stop their process trees on cancellation.
- Record the tool, arguments, authorization decision, result, and validation outcome without logging secrets by default.

Permission checks and OS isolation have different roles. The implementation must document the actual isolation available on each platform and fail closed for actions that require an unavailable boundary. Early experiments remain read-only or run in an explicitly isolated workspace until the security mechanisms are implemented and verified.

## 7. Code context and memory

Do not send an entire repository to the model by default. Retrieve and rank only the context needed for the current operation.

| Technology | Role |
| --- | --- |
| [Tree-sitter](https://github.com/tree-sitter/tree-sitter) | Parse supported languages and extract structural information |
| Ripgrep | Locate text and narrow candidate files |
| SQLite FTS5 | Index and retrieve repository text |
| LSP integrations | Add semantic symbols, references, types, and diagnostics when a suitable language server is available |
| Git | Supply history and diffs, and support explicit recovery workflows |
| Compilers and linters | Provide task-specific validation evidence |

Tree-sitter provides syntax structure; semantic type and reference resolution may require an LSP server or compiler. LSP support can be added incrementally without becoming a prerequisite for basic repository search.

Honor ignore rules and explicit exclusions, bound file sizes and result counts, and attach paths and source ranges to retrieved snippets. Track file changes so stale index entries are refreshed before use. Store sessions separately from the code index even if both use SQLite.

A mandatory vector database is deferred. First measure how far syntax analysis, text search, and a disciplined context budget can take the small-model agent.

## 8. Repository organization

The implementation is a Cargo workspace. The [development guide](development.md#crates-and-dependency-direction) lists the current crates and their dependency rules. The tree and table below are the original proposal; some crate names differ.

```text
CAMLO/
├── Cargo.toml
├── crates/
│   ├── camlo-core/
│   ├── camlo-inference/
│   ├── camlo-agent/
│   ├── camlo-tools/
│   ├── camlo-context/
│   ├── camlo-memory/
│   ├── camlo-policy/
│   ├── camlo-hardware/
│   ├── camlo-protocol/
│   ├── camlo-cli/
│   └── camlo-tui/
├── models/
├── benchmarks/
├── research/
├── tests/
├── docs/
└── .github/
```

| Crate or directory | Responsibility |
| --- | --- |
| `camlo-core` | Shared domain types, errors, and core contracts |
| `camlo-inference` | Runtime adapters, model loading, and server supervision |
| `camlo-agent` | Task planning, execution loop, and validation orchestration |
| `camlo-tools` | File, Git, test, and diagnostic tool implementations |
| `camlo-context` | Repository discovery, parsing, search, and context selection |
| `camlo-memory` | SQLite sessions and FTS5 index persistence |
| `camlo-policy` | Permission decisions and platform isolation adapters |
| `camlo-hardware` | Hardware discovery and profile recommendations |
| `camlo-protocol` | Versioned messages and tool schemas |
| `camlo-cli` | CLI commands and initial local API entry point |
| `camlo-tui` | Interactive terminal client using the shared core |
| `models/` | Model manifests and acquisition instructions; keep large weights outside Git |
| `benchmarks/` | Task fixtures, evaluation harnesses, and measurement definitions |
| `research/` | Python experiments, fine-tuning, and model evaluations |
| `tests/` | Cross-component scenarios and reusable fixtures |
| `docs/` | Architecture, decisions, setup, and contributor documentation |
| `.github/` | CI workflows and collaboration templates |

Keep frontend dependencies out of the core and inference details behind the backend interface. Add crates as their responsibilities become executable rather than creating empty scaffolding.

## 9. Quality and evaluation

**First research objective:** demonstrate that a local agent using a model with fewer than 3 billion parameters can resolve concrete development tasks on a computer with 8 GB of RAM and no dedicated GPU.

This is a hypothesis to test. General equivalence with Codex or Claude Code is not established; any comparison must identify the tasks, conditions, and measured outcomes.

### Metrics

| Metric | Measurement |
| --- | --- |
| Task Success Rate | Share of attempted tasks meeting predefined acceptance criteria |
| Test Pass Rate | Passed checks relative to executed checks, with skipped and failed-to-run checks reported separately |
| Tool Call Accuracy | Share of proposed tool calls meeting defined intent, schema, and argument criteria |
| Patch Success Rate | Share of proposed patches that apply cleanly and pass stated structural checks |
| Peak Memory | Peak RAM for the full process tree and peak VRAM where used; record system memory pressure separately |
| Tokens/s | Generated tokens per second with tokenizer and counting method recorded |
| TTFT | Time from generation request to first output token; report model startup separately |
| Task Latency | End-to-end time to a terminal task state, including tools and validation |
| Regression Rate | Share of completed tasks introducing failures in checks that passed before the change |

A patch that applies is not necessarily correct. Task success requires independent acceptance checks. Report failed, timed-out, and memory-exhausted attempts rather than excluding them from results.

### Evaluation method

Create a small benchmark suited to constrained machines, with fixed repository revisions, reproducible dependencies, explicit expected behavior, and tasks in French and English. Compare the same workloads before and after optimizations.

Record hardware, OS, model and artifact checksums, runtime revision, quantization, prompt template, context size, thread count, offload settings, sampling configuration, retry budget, and tool permissions. Distinguish cold and warm runs and repeat measurements to show variability. A fixed seed alone does not guarantee identical output across backends or hardware.

Use [SWE-bench](https://github.com/SWE-bench/SWE-bench) as a complementary source of real software repair tasks. Record the subset and evaluation environment explicitly; benchmark infrastructure can have resource requirements beyond CAMLO's 8 GB target. Do not present results on a custom subset as a full benchmark score.

### Engineering checks

As Rust components are introduced, CI should run formatting, Clippy, relevant unit and integration tests, and CLI smoke checks on Linux and Windows. CPU-only checks must not require a paid API or GPU. Keep model-dependent evaluation separate from fast deterministic checks, with pinned artifacts and reproducible setup.

Offline validation must exercise the normal user entry point with network access unavailable after preparation. Security checks must cover denied operations, workspace escapes, cancellation, and subprocess cleanup before enabling mutation tools in normal workflows.

## 10. Development sequence

| Phase | Mission | Evidence required before moving forward |
| --- | --- | --- |
| 01 | Hardware detection and model selection | Report detected resources and explain conservative profile recommendations on Linux and Windows |
| 02 | Local inference runtime | Start, query, cancel, and stop a pinned local model on CPU without network access after setup |
| 03 | Tool-call protocol | Parse and validate typed calls; reject malformed or unsupported requests deterministically |
| 04 | Repository analysis and indexing | Retrieve relevant context from fixed fixtures within explicit size and token budgets |
| 05 | Agent harness | Complete bounded read-only or isolated task loops and report validation evidence |
| 06 | Sandbox and permissions | Verify authorization and platform isolation before enabling ordinary workspace mutation |
| 07 | Terminal interface | Expose progress, diffs, permission decisions, cancellation, and outcomes through the shared core |
| 08 | Benchmarks and optimization | Publish comparable quality, latency, and memory measurements on the target hardware |
| 09 | Specialized fine-tuning | Improve a measured weakness against a fixed baseline and separate held-out evaluation tasks |
| 10 | Community distribution | Provide reproducible packages, offline preparation instructions, and reviewed licenses and notices |

Security boundaries shape the design from phase 01, even though full sandbox implementation is phase 06. Phase 05 must remain read-only or explicitly isolated. Fine-tuning follows evidence from the harness and benchmarks so training addresses observed limitations.

## References

- [llama.cpp](https://github.com/ggml-org/llama.cpp) and [llama-server](https://github.com/ggml-org/llama.cpp/tree/master/tools/server)
- [llama.cpp grammars and JSON Schema support](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md)
- [Candle](https://github.com/huggingface/candle)
- [Tree-sitter](https://github.com/tree-sitter/tree-sitter)
- [Ripgrep](https://github.com/BurntSushi/ripgrep)
- [SQLite FTS5](https://www.sqlite.org/fts5.html)
- [Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
- [SWE-bench](https://github.com/SWE-bench/SWE-bench)

Model-specific sources are linked in the candidate and license sections. Pin exact versions and artifact revisions when implementing and evaluating this design.
