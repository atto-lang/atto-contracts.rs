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

## AI implementation handoff (proposed, not verified)

### Architectural purpose

Own compatibility checks for versioned behavioral contracts, not canonical contract syntax or compiler semantics.

### Module boundaries

Current inspected entry point: `src/main.rs`, with `input` module and unit tests. `Cargo.toml` defines the package. Preserve existing examples and CLI behavior. Proposed files (create only after inspecting current tree): schema.rs: typed contracts; interval.rs: current interval model; compare.rs: substitutability; solver.rs: future predicate adapter; tests/fixtures/: old/new pairs.

### Dependencies and integration contracts

atto-spec owns contract semantics; atto-formal-verification owns reusable solver obligations; compiler exporters provide stable API IDs and source spans. Pin schema versions and source revisions; reject missing or incompatible inputs rather than silently translating semantics. Backend support must be recorded per target, not inferred from a host-only test.

### Implementation phases

- [ ] Preserve existing interval CLI and separate parser/checker.
- [ ] Add typed contract manifests with identity/version checks.
- [ ] Derive contracts from compiler exports.
- [ ] Extend to relational predicates and explicit UNKNOWN on solver exhaustion.
- [ ] Register executed regression and counterexample receipts across backends.

### Acceptance and verification

For old precondition P and new P', prove P implies P'; for guarantees under old admissible inputs prove new guarantee implies old. Check boundary/extreme values, removed APIs, malformed manifests, and deliberately reversed containment. Never certify a behavioral claim from interval declarations alone.

Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` where supported; execute documented examples and assert stdout, stderr and exit status. Record toolchain, exact head/tree SHA, commands, actual steps, results, fixture counts and negative controls. These commands are proposed gates, not an executed receipt. Distinguish bounded models, solver proofs, unit tests and actual generated guest execution.

### Agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions first. Inspect main, existing PRs, issues and relevant legacy work. Update existing candidates rather than duplicate changes; resolve conflicts semantically and requalify changed trees. Start each implementation slice with a failing regression and a scoped draft PR. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) contracts; distinguish Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime support where applicable. Zero-step CI is NOT_EXECUTED. Alternate private CI requires independently approved exact source/destination transfer, verified tree identity and no cross-org credentials. Preserve all review gates. At handoff record status, blockers and the next smallest testable slice.
