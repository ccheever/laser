# Development style traces in K

This is an experimental partial port of exact-style. The [file ledger](coverage.csv)
distinguishes the tested portions from the remaining Rust work. The private
adapter bypasses all four original production modules. The engine, contract,
plan and style API types are still supplied by their Rust crates.

## Interface

Names in the second column have the `es_` prefix. K takes UTF-8, plan bytes
and numeric snapshot observations. The caller lends storage until return.
The table owner retains the checked tape and typed omission cells and
releases them together. A failed installation publishes no table. The
caller drops a private result on an evaluation failure or trap.

| Rust public item | K operation and state owner |
| --- | --- |
| style_property | property computes exact matches, prop rejection and the three closest names using byte distance and a stable lexical tie break |
| StyleRead for CoreEngine, style_trace, style_trace_from | trace_start chooses whether to compile and requests snapshot and table reads. The engine owns the committed frame. |
| read_trace | origin, value, key, theme and links select owner, value, range, overlay and ancestor. Rust supplies row_json, source ranges and the typed output vector. |
| SelectionTable and Deref to contract::DevelopmentTable | install checks the envelope and rebuilds the location catalogue for contract. Rust holds the public target of Deref. |
| SelectionTable::read | install, parse and decode verify the SHA and install omitted records in an indexed tape |
| selection, token_selection | lookup and token select by row, tuple and darkness. A Rust OnceLock keeps a borrowed JSON view alive. |
| selection_program | program validates and extracts the byte array. The external Plan decoder constructs the evaluation object. |
| selection_reads | walk, reads and order decode instructions, manage pending derives and sort and deduplicate path indexes |
| omitted, omitted_counted | omitted probes the installed index and charges visits including deferred failure and the test-only scan |
| selection::resolve (internal) | select, code and resolve control winner, guards, input type and read requests. Rust invokes eval_at and projects the requested return values. |

## Running

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the pinned tools, writable scratch directories and Exact3 checkout.
Run these commands in this directory with offline Cargo dependencies,
Python 3, Node, clang and llvm-ar available.

```sh
./check.sh
./check.sh bench
```

The normal run joins [order](order) before reading any Rust, verifies and
builds both targets, checks freshly harvested vectors, runs native parity,
Wasm and mutation checks, then links the static K library into a disposable
Exact3 workspace. Build-only mode is `./check.sh build`. Run the full
command last to restore the complete [evidence](evidence.json). The bench
command leaves evidence alone. The private workspace is port_style beside
the Cargo target directory. Use fresh scratch when changing reference pins.

Excluded scaffolding comprises 606 adapter lines, 436 harness and driver
lines under oracle, 4 wrapper lines, 111 lines of K test helpers, 90 lines
of generated vectors and 25 mutation definitions. The 2,825 lines under
vendor are shared dependencies. See [research](research.md) for limits
and [raw baseline samples](oracle/timing.txt) for timing and memory.
