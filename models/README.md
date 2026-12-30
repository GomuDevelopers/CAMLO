# CAMLO Model Guide

## Selected First Model

**Qwen3.5-0.8B · GGUF Q4_0 · llama.cpp · 4,096-token initial context**

CAMLO starts with this model so more developers can download, test, and explore local agents on the computers they already have. This is an accessibility and research baseline. Useful engineering task completion must still be demonstrated by the agent harness and independent validation.

## Official Sources

| Resource | Publisher | Link |
| --- | --- | --- |
| Original post-trained model | Qwen / Alibaba | [Qwen3.5-0.8B](https://huggingface.co/Qwen/Qwen3.5-0.8B) |
| Original configuration | Qwen | [config.json](https://huggingface.co/Qwen/Qwen3.5-0.8B/blob/main/config.json) |
| Model license | Qwen | [Apache 2.0 license](https://huggingface.co/Qwen/Qwen3.5-0.8B/blob/main/LICENSE) |
| GGUF conversion repository | ggml-org, the llama.cpp organization | [Qwen3.5-0.8B-GGUF](https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF) |
| Q4_0 file metadata and checksum | ggml-org | [Qwen3.5-0.8B-Q4_0.gguf](https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/blob/main/Qwen3.5-0.8B-Q4_0.gguf) |
| Direct Q4_0 download | ggml-org | [Download GGUF](https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/resolve/main/Qwen3.5-0.8B-Q4_0.gguf) |
| Inference runtime | ggml-org | [llama.cpp](https://github.com/ggml-org/llama.cpp) |

Qwen publishes the original model. ggml-org publishes the GGUF conversion used for CAMLO's baseline. These are distinct sources; CAMLO does not publish or bundle the weights in this Git repository.

## Why This Model?

1. **Broader access.** A small model offers a practical starting point for developers without a dedicated GPU. CAMLO will evaluate CPU execution on 4–8 GB machines, with 8 GB as the primary target.
2. **A smaller initial download.** The approximately 563 MB Q4_0 file limits the bandwidth and storage needed to join the experiments, which matters where connectivity is costly or unreliable.
3. **Local experimentation.** Once the model, runtime, and project dependencies are installed, the intended workflow uses local inference without a paid API or ongoing internet connection.
4. **An open model license.** The upstream Apache 2.0 license provides a clear basis for community use and adaptation, with its terms and required notices preserved when redistributing artifacts.
5. **A common research baseline.** Starting with the same model and quantization helps contributors compare context selection, tool protocols, validation, latency, and memory consumption.
6. **A test of the harness.** Rust handles search, permissions, tool execution, and checks deterministically. This lets us investigate how much useful work a small model can accomplish with that support.

Accessibility is the reason for the selection. We will measure performance before recommending this model for complex development tasks. Larger models remain available for future comparisons through the inference abstraction.

## Upstream Specifications

| Property | Upstream value |
| --- | --- |
| Model | Qwen3.5-0.8B, post-trained variant |
| Language model parameters | Approximately 0.8 billion |
| Language model layers | 24 |
| Architecture | Hybrid Gated DeltaNet and Gated Attention |
| Native context | 262,144 tokens |
| License | Apache 2.0 |

Sources: [Qwen model card](https://huggingface.co/Qwen/Qwen3.5-0.8B) and [configuration](https://huggingface.co/Qwen/Qwen3.5-0.8B/blob/main/config.json). The upstream model includes vision capabilities; CAMLO's initial baseline uses text workflows only.

## Available GGUF Artifacts

| Format | Approximate file size | CAMLO role |
| --- | --- | --- |
| Q4_0 | 563 MB | Selected first baseline |
| Q8_0 | 834 MB | Optional quality and memory comparison |
| BF16 | 1.56 GB | Optional higher-precision reference |

Sizes are rounded decimal download sizes reported by the [ggml-org repository](https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF). They do not measure total runtime memory. Q4_0 is a starting tradeoff; its effect on task quality must be evaluated against other formats.

## Initial CAMLO Profile

| Setting | Selected target |
| --- | --- |
| Model | Qwen3.5-0.8B |
| Runtime | llama.cpp, initially through a supervised local server |
| Artifact | `Qwen3.5-0.8B-Q4_0.gguf` |
| Quantization | Q4_0 |
| Context budget | 4,096 tokens, including input and generated output |
| Total system RAM | 4–8 GB evaluation range; 8 GB primary target |
| Dedicated GPU | Not required by the baseline design |
| Inference | Local |

This table is the intended integration profile, not a configuration format already supported by CAMLO. Pin and test a llama.cpp revision that supports the model before publishing runtime setup instructions.

The 262,144-token native context is an upstream capability, not the initial CAMLO setting. The smaller context budget is intended to keep resource use bounded. Measure model memory, cache and inference buffers, OS headroom, repository indexing, and tool subprocesses together.

## Download the Weights

These commands only download the selected artifact. They do not install llama.cpp or run a CAMLO agent. Run them from the root of your CAMLO checkout; `models/` is the local storage directory and GGUF files are ignored by Git.

### Linux

Requires `wget`. The `-c` option resumes an interrupted transfer.

```bash
mkdir -p models
wget -c \
  'https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/resolve/main/Qwen3.5-0.8B-Q4_0.gguf' \
  -O models/Qwen3.5-0.8B-Q4_0.gguf
```

### Windows PowerShell

Requires `curl.exe`. `--continue-at -` resumes a partial download; `--location` follows the download redirect.

```powershell
New-Item -ItemType Directory -Force -Path models | Out-Null
curl.exe --fail --location --continue-at - --output models/Qwen3.5-0.8B-Q4_0.gguf "https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/resolve/main/Qwen3.5-0.8B-Q4_0.gguf"
```

### Verify the Download

The [upstream Q4_0 file page](https://huggingface.co/ggml-org/Qwen3.5-0.8B-GGUF/blob/main/Qwen3.5-0.8B-Q4_0.gguf) reports this SHA-256, checked on December 30, 2026:

```text
57d1997790d1744fba5b40a7317df71ea5e2acee28c47e78f0cce39c0703f8cf
```

On Linux:

```bash
sha256sum models/Qwen3.5-0.8B-Q4_0.gguf
```

On Windows PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 models/Qwen3.5-0.8B-Q4_0.gguf
```

Compare the resulting hash with the value above; hexadecimal letter case does not matter. Do not use a file with a mismatched checksum. The `main` download link can change: if upstream replaces the artifact, review its revision and update the expected checksum before adopting it. Benchmark records must identify the exact artifact checksum and source revision.

## Validation Before Broader Use

Evaluate French and English requests, structured tool calls, patch applicability, task success, regressions, latency, and full-task memory use. Early agent experiments remain read-only or explicitly isolated until permissions and sandboxing are implemented.

The challenge is to turn a small model into a useful development assistant through careful orchestration and verification. Selecting Qwen3.5-0.8B establishes where that work starts; it does not establish that the challenge has been solved.
