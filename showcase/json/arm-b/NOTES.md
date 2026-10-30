# Arm (b): simdjson 5.0.4

[observed] `../harness/build.rs` checks SHA-256
`827417bcf88309df170962e7bd1b4b4a4992d5d4e5cb82a0442ada9530e916d2`
of the locally supplied `simdjson-5.0.4.tgz`, extracts that verified archive
under Cargo's ignored output directory, and compiles its amalgamation plus
`../harness/simdjson_bridge.cpp`. It never trusts the adjacent extracted
tree and uses no network. The upstream archive includes Apache-2.0/MIT
licensing; no amalgamation or dataset bytes are tracked here.

[observed] C++ flags are `clang++ -std=c++17 -O3 -mcpu=native -DNDEBUG -fPIC
-c`; `ar crs` creates a static library linked into the Rust executable with
the system libc++. Runtime dispatch is forced by `validate_utf8("",0)` before
the context is allocated and before all timed calls. The chosen implementation
is recorded in every measurement. `SIMDJSON_PADDING == 64` is asserted at
compile time. Source: `build.rs`, `simdjson_bridge.cpp`.

[observed] The context uses
`get_active_implementation()->create_dom_parser_implementation(capacity+1,
1025, impl)` and `dom::document::allocate(capacity+1)` before timing. The
1025 depth slots allow exactly 1024 open JSON containers; the differential
checks both sides of that boundary. Tier (ii) calls the reachable exposed
**internal** `stage1(src,n,stage1_mode::regular)` and observes
`n_structural_indexes` / `structural_indexes`. It checks neither grammar nor
numeric refusals. A quote is escaped by an odd contiguous backslash run,
including on malformed input outside strings; the scalar arms use this same
lexical definition. API stability is limited to this pinned release.

[observed] Tiers (i) and (iii) use the eager DOM implementation's `parse`
entry, which runs stage 1 and stage 2. Tier (i) discards its result; tier
(iii) retains the DOM. There is no standalone eager whole-document boolean
validator in the inspected public API. Merely starting On-Demand iteration
or skipping values does not validate the document. An experimental recursive
typed On-Demand walk was 1.263× slower on the ten parity files in nine
interleaved rounds, and accepted `falsy` (`jsonchecker/fail65.json`) contrary
to the contract. DOM is the fastest complete route among these investigated
routes. The rejected diagnostic remains reachable with `--tier 1 --stage
ondemand`; it is not one of the four correctness arms or a reported baseline.
Evidence: `../bench/candidate-disagreements.json` and its linked recording.

[observed] The benchmark does not copy or traverse the DOM to manufacture a
common layout during timing. The untimed recursive projection preserves
member order, duplicate keys and string bytes, and compares numeric type/value
bits with the other arms. Stage-2 profiles reuse the index and reset
`next_structural_index` before each serial call. Both stage and whole-parse
timings include the incumbent's numeric conversion. No substitute parser is
used for simdjson refusals.
