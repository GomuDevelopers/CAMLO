# CAMLO

**Local AI agents. Small language models. Built for Cameroon and beyond.**

CAMLO is an open-source initiative building efficient local AI agents powered by small language models (SLMs). Its mission is to make advanced software engineering, cybersecurity, and AI tools accessible to developers in Cameroon and beyond.

The project centers on a Rust agent harness that coordinates local inference, repository context, tools, permissions, and validation to complete concrete engineering tasks.

## Technical Foundations

The primary target is a Linux or Windows computer with **8 GB of RAM and no dedicated GPU**. Core workflows should run offline once models, dependencies, and project toolchains are installed, with no paid API required. French and English are both target languages.

The selected foundation is **Rust + Tokio**, with **llama.cpp** for inference, **GGUF** model artifacts, and **Q4_K_M** as the initial quantization target. Models remain interchangeable through an inference abstraction. Tree-sitter, Ripgrep, and SQLite FTS5 will support focused repository context; a policy engine will control tool execution.

Read the [technical architecture](docs/architecture.md) for the system diagram, full technology stack, candidate models, hardware profiles, crate responsibilities, evaluation metrics, and development sequence.

These are design commitments and evaluation targets. The runtime and agent components are not yet implemented in this repository.

## Why CAMLO?

Powerful AI tools should be accessible to developers working with limited hardware, expensive connectivity, or unreliable internet access. CAMLO aims to reduce these barriers through smaller models and agents designed to run locally.

We want developers to spend more time building, learning, and solving problems in their communities, with tools they can understand, adapt, and improve.

## Our Approach

- **Local execution:** Design agents that can perform core tasks on the developer's machine, reducing dependence on cloud services.
- **Efficient models:** Explore small language models that balance usefulness, memory requirements, and inference speed.
- **Practical workflows:** Focus on well-defined tasks where agents can provide useful, verifiable results.
- **Accessibility:** Prioritize clear documentation and consider hardware and connectivity constraints from the start.
- **Community development:** Build openly with contributors from Cameroon and the wider developer community.

Actual hardware requirements will be validated for each supported model, context size, and workload.

## Planned Areas of Work

### Software Engineering

Assist developers with understanding codebases, investigating bugs, writing tests, improving documentation, and handling repetitive development tasks.

### Cybersecurity

Support defensive workflows such as secure code review, configuration checks, and explaining security findings in projects developers own or are authorized to assess.

### AI Tools and Experimentation

Help developers explore local model inference, prototype task-specific agents, and evaluate how small models perform on practical workloads.

These areas describe the project's intended direction, rather than a list of released features.

## Getting Started

Clone the repository and open the project directory:

```bash
git clone https://github.com/GomuDevelopers/CAMLO.git
cd CAMLO
```

Runtime requirements, model setup, and instructions for running agents will be documented alongside their implementations.

## Development Roadmap

| Phase | Focus |
| --- | --- |
| 01 | Hardware detection and model selection |
| 02 | Local inference runtime |
| 03 | Tool-call protocol |
| 04 | Repository analysis and indexing |
| 05 | Agent harness |
| 06 | Sandbox and permissions |
| 07 | Terminal interface |
| 08 | Benchmarks and optimization |
| 09 | Specialized model fine-tuning |
| 10 | Community distribution |

Early agent experiments must remain read-only or explicitly isolated until permission and sandbox mechanisms are implemented and verified. See the [development sequence](docs/architecture.md#10-development-sequence) for completion criteria.

Our first research objective is to demonstrate useful development task completion with a model under **3 billion parameters**, **8 GB of system RAM**, and **no dedicated GPU**. Benchmark results will determine what is achievable.

## Contributing

Contributions are welcome, whether you write code, test models, improve documentation, or share feedback from your development environment.

Useful ways to contribute include:

- Describe a concrete workflow you would like a local agent to support.
- Share hardware constraints and the challenges you face with existing AI tools.
- Propose model evaluations with reproducible results.
- Improve documentation, examples, and learning resources.
- Submit focused pull requests that explain the problem, the change, and how it was checked.

For substantial changes, start by opening an issue in the [CAMLO repository](https://github.com/GomuDevelopers/CAMLO) to discuss the approach.

## Community

CAMLO starts with the needs of developers in Cameroon and welcomes contributors everywhere. Our goal is to build useful tools together and share what we learn about making local AI more accessible.
