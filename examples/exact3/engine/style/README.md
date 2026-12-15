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
| style_property | property searches the vendored schema ROM for exact matches, prop rejection and the three closest names using byte distance and a stable lexical tie break |
| StyleRead for CoreEngine, style_trace, style_trace_from | trace_start chooses whether to compile and requests snapshot and table reads. The engine owns the committed frame. |
| read_trace | site, context, origin, value, key, theme and links select owner, value, range, overlay and ancestor. Rust supplies row_json, source ranges and the typed output vector. |
| SelectionTable and Deref to contract::DevelopmentTable | install checks the envelope and rebuilds the location catalogue for contract. Rust holds the public target of Deref. |
| SelectionTable::read | install, parse and decode verify the SHA and install omitted records in an indexed tape |
| selection, token_selection | lookup and token select by row, tuple and darkness. A Rust OnceLock keeps a borrowed JSON view alive. |
| selection_program | program validates and extracts the byte array. The external Plan decoder constructs the evaluation object. |
| selection_reads | walk, reads and order decode instructions, manage pending derives and sort and deduplicate path indexes |
| omitted, omitted_counted | counted and omitted probe the installed index and charges visits including deferred failure and the test-only scan |
| selection::resolve (internal) | select, completion, code and resolve control the winner, guards, input type, read requests and diagnostic codes. Rust invokes eval_at and projects the requested return values. |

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

The 865 implementation lines exclude 3,236 shared K lines. The oracle
contains 597 adapter lines, 569 harness and driver lines, 446 K helper
and test lines, 266 generated vector lines and 102 mutation definitions.
The seven-line wrapper and 29 lines of supplemental recheck.py also stay
outside the implementation count. The latter checks the second occurrence of three
operators that the discovery report printed without column numbers.

The [discovery runs](oracle/km) retain the initial results of kmutate.
The normal check replays targeted faults on the joined library and
requires a failing test. Set MUTATION_JOBS to control parallelism
(default one). See [research](research.md) for limitations and the
[raw samples](oracle/timing.txt) for timing and memory.
