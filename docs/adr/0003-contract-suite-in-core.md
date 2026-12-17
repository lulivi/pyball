# The contract suite lives in the core's integration tests

🇬🇧 English | 🇪🇸 [Español](0003-contract-suite-in-core.es.md)

The contract suite is `core/tests/contract/`, an integration test of the `pyball` crate,
and no longer a crate of its own. [ADR 0001](0001-rust-core-behind-contract-suite.md) kept
it apart so one suite could check the Python core and the Rust core alike. The Python
core is gone and no other core implements `/api/v1`, so that reason went with it.

The suite stays black-box: it starts the crate's binary, `CARGO_BIN_EXE_pyball`, and
reaches it only over HTTP and through `data/`, never through `pyball::`. `cargo test` in
`core/` runs it with the core's other tests, so `make core`, the `core` CI job and
`cargo llvm-cov` include it, and the core's coverage counts the code it reaches.

## Considered options

- **Keep `contract/` as its own crate.** It needs its own target, its own `Cargo.lock`
  and its own CI job, and measuring the core's coverage with it means building an
  instrumented binary by hand and pointing the suite at it.
