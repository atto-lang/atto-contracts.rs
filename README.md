# Check compatibility of interval contracts

Compare declared integer input and output ranges by API name. An existing API must continue accepting its old input interval and keep its output within the old guarantee.

## Input

Each non-comment record contains `NAME IN_MIN IN_MAX OUT_MIN OUT_MAX`, with inclusive signed 64-bit bounds. Duplicate names and inverted intervals are errors.

## Run

```sh
cargo run --locked -- examples/baseline.txt examples/candidate.txt
```

Expected stdout:

```text
resize: input interval narrowed
```

The sample exits 1 for an incompatibility. Compatible inputs exit 0 and invalid contract files exit 2.

Run the Rust tests with `cargo test --locked`.

## Future work

The checker compares declarations in this interval model. Compiler-derived contracts, predicates spanning inputs and outputs, and behavioral regression testing are future work.

## Input limits

File inputs must be regular files and are limited to 1 MiB per file.

## CLI contract

Standalone source invocation: `cargo run --locked -- BASELINE CANDIDATE`. Compares declared integer interval contracts; exit 0 compatible, 1 incompatible, 2 invalid. This is not proof of behavioral compatibility or compiler-extracted contracts. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
