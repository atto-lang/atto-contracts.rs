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
