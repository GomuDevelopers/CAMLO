# Message Protocol

`camlo-protocol` defines the messages exchanged by the model, the harness and the
frontends. This document describes protocol version **1**. No component uses it
yet: the parser, tools and frontends are separate tickets.

## Messages

| Message | Direction | Schema | Examples |
| --- | --- | --- | --- |
| `CommandEnvelope` | Frontend to harness | [command](../crates/camlo-protocol/schemas/command.json) | [command](../crates/camlo-protocol/examples/command.json) |
| `EventEnvelope` | Harness to frontends and journal | [event](../crates/camlo-protocol/schemas/event.json) | [event](../crates/camlo-protocol/examples/event.json) |
| `ModelMessage` | Model to harness | [model message](../crates/camlo-protocol/schemas/model-message.json) | [model message](../crates/camlo-protocol/examples/model-message.json) |

Each example file holds an array of independent messages. A message contains
`protocol_version`, and a `type` field identifies each variant.

Inference requests, stream events and provider capabilities are also defined in
the crate. They stay within the process, so they have no version or published
schema.

### Model output

The model returns exactly one of these outputs:

- `action`: request one action, either `read_file` or `replace_text`.
- `answer`: answer a question without changing anything.
- `complete`: claim that the work is done. The harness decides the task outcome
  from validation reports, not from this claim.

`read_file` takes an inclusive range of lines, starting at 1. `replace_text`
requires text that occurs exactly once in the file. Paths are kept as written:
resolving and authorizing them is the responsibility of the workspace and policy
components.

### Validation outcomes

Only `passed` is evidence of success. `failed` means that the check ran and
reported a failure, `skipped` that it was deliberately not run, and `incomplete`
that it could not start or did not run to its end.

## Rejected input

`decode` accepts a message only if it follows the contract completely:

| Input | Error |
| --- | --- |
| More than 1 MiB | `TooLarge`, before parsing |
| Invalid JSON or UTF-8, trailing data, excessive nesting | `Malformed` |
| A protocol version other than 1 | `UnsupportedVersion`, before reading other fields |
| Missing or non-integer protocol version | `Invalid` |
| Unknown action or variant | `Invalid` |
| Unknown, missing or duplicate field | `Invalid` |
| Wrong type, value or length | `Invalid` |
| Object written as an array | `Invalid` or `UnexpectedStructure` |

Text limits count Unicode characters, as JSON Schema does. `encode` applies the
same size limit, so it cannot produce a message that `decode` finds too large.

JSON Schema cannot express every rule. Only `decode` rejects duplicate keys and a
line range that ends before it starts. Decoding never grants a permission, and
error details can quote untrusted input.

## Compatibility policy

- A build supports exactly one protocol version. There is no negotiation or
  automatic conversion.
- Unknown fields and variants are rejected, so adding, removing or changing one is
  a breaking change that requires a new version number.
- Before the v0.1.0 release, version 1 can still change without a new number.
- Documentation changes that leave accepted messages identical keep the version.

After an intentional change, regenerate the schemas, review the difference and
update the examples. In Bash:

```bash
CAMLO_UPDATE_SCHEMAS=1 cargo test --package camlo-protocol --test published_contract
```

In PowerShell, set `$env:CAMLO_UPDATE_SCHEMAS = "1"` first and remove it afterwards.
Without this variable, the test fails when a schema is outdated, an example does
not round-trip or a tagged variant has no example.
