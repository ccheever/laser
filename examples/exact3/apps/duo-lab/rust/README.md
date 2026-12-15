# Duo Lab data

| Rust surface | K counterpart and owner |
|---|---|
| DuoData, DataSource::query, answer | duo_answer selects production defaults. duo_query selects the schema and validates requests before publication. Each invocation owns its generator and writes canonical plan bytes into a caller loan. |
| Lcg::index, sentence, paragraph, rng, size | DuoWriter carries state, factor, draw count and next byte. duo_draw advances once per choice. |
| items, document, feed, keyboard_rows | duo_items, duo_document, duo_feed, duo_rows with duo_row write ordered records, IDs and text from K constants. |
| export! exact_logic_stateless, exact_logic_abi | labi_export selects the flags and version |
| exact_logic_create, exact_logic_destroy, exact_logic_alloc, exact_logic_dealloc | Logic ABI session and host pointer ownership. The foreign caller pairs loans and releases. |
| exact_logic_call, exact_logic_output, exact_logic_output_len | Logic ABI dispatch to duo_answer. The session retains the last published response. |

The benchmark compares a full feed query including publication as a Value.

## Running and scope

The caller supplies disjoint byte storage. Discard the entire unpublished buffer on a negative result. The module adapter decodes K output into a Rust Value, projects status codes and hosts the foreign pointers. The unchanged vendored ABI adapter adds 690 lines, including its unused build script. The application supplies no Rust generator.

Use the pinned Exact3 checkout as `RUST_TREE`. Supply `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` from the lane environment.

- `./check.sh` rebuilds the oracle, compares frozen vectors, runs Native, ASan/UBSan, Pilot, Wasm, mutations and the Rust adapter tests, then writes [evidence](evidence.json).
- `./check.sh k` builds the native and Wasm libraries with Lean without requiring the Rust checkout. [Source order](oracle/order) lists the joined inputs.
- `./check.sh bench` prints paired samples. [Research](research.md) records the comparison and its limits.

[Coverage](coverage.csv) stops at rung 2. No other crate at the pin depends on this app. The upstream tests run unchanged through the adapter. They cannot supply the missing downstream suite.

Local scaffolding has 207 Rust harness and benchmark lines, 115 Rust adapter lines, 193 Python lines, 13 JavaScript lines, 4 shell lines and 13 private K test lines. These counts exclude frozen vectors, generated bindings and vendor code.
