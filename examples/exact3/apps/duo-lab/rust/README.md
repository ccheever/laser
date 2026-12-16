# Duo Lab data

| Rust surface | K counterpart and owner |
|---|---|
| DuoData, DataSource::query, answer | duo_loan sizes the output. duo_answer selects production defaults. duo_query selects the schema and validates requests before publication. Each invocation owns its generator and writes canonical plan bytes into a caller loan. |
| Lcg::index, sentence, paragraph, rng, size | DuoWriter carries state, factor, draw count and next byte. duo_draw advances once per choice. |
| items, document, feed, keyboard_rows | duo_items, duo_document, duo_feed, duo_rows with duo_row write ordered records, IDs and text from K constants. |
| export! exact_logic_stateless, exact_logic_abi | labi_export selects the flags and version |
| exact_logic_create, exact_logic_destroy, exact_logic_alloc, exact_logic_dealloc | Logic ABI session and host pointer ownership. The foreign caller pairs loans and releases. |
| exact_logic_call, exact_logic_output, exact_logic_output_len | Logic ABI dispatch to duo_answer. The session retains the last published response. |

Each call starts a fresh generator. `duo_loan` requests storage by result shape. A negative status invalidates the entire candidate. The ABI session keeps its last successful publication alive through a rejected request. Rust owns the pointer loans and projects the plan bytes as a foreign Value. Its private test helpers expose the original controls for size, draws and repeated generation.

The seeded comparison runs one million names and argument lists through both entry points against the pinned Rust provider. It compares successful records byte for byte and checks the error payloads. Invalid UTF-8 is refused before creating a Rust string. A separate session probe exercises the exported foreign interface through the vendored K ABI. The repeated feed case uses a 64 KiB local in the test, so the Wasm replay reserves a 1 MiB stack.

## Reproduce

Use the pinned lane environment. Set `RUST_TREE` to the Exact3 checkout and keep build products under `CARGO_TARGET_DIR`. The [evidence](evidence.json) records the compiler and Rust versions, commands and counts. The check compares shared files with the newest published base snapshot. It validates every named test in the compiler’s version 2 report. A timeout, missing test or incomplete entry fails the check, including during fault injection. [Source order](oracle/order) describes the join.

- `./check.sh` runs locked offline Cargo tests, regenerates the answers in scratch, checks the committed vectors, runs the native, sanitizer, Pilot and Wasm replays, and checks the adapters. Each early-return control must change an observed result or fail a test. A separate control must detect a correct Rust answer that skips K on one branch. See the [audit response](AUDIT-RESPONSE.md).
- `./check.sh k` builds native and Wasm with Lean without reading the Rust checkout.
- `./check.sh replay` joins the sources and tests the copied tree against committed vectors on Wasm. From the crate directory run the following for each implementation file, including files that contain only constants.

```sh
kmutate lib.lsrk --root . --run 'python3 oracle/check.py replay'
```

[Mutation results](oracle/kmutate.tsv) list the sampled faults. `./check.sh bench` prints paired timings and allocation totals. See [research](research.md) for limitations.

[Coverage](coverage.csv) stops at rung 2. The crate's own tests pass through K. No real dependent at the pin supplies the additional suite required by rung 3.

## Scaffolding

The local harness and benchmarks use 327 Rust lines, 340 Python lines, 13 JavaScript lines and 4 shell lines. The application adapter adds 115 Rust lines. The private K tests use 63 lines. These counts exclude generated bindings, vector data and vendor code. The dependency adapters add 1145 vendored Rust lines.
