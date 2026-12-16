# Contract preflight fixtures

This group owns four integration test files. They declare **no public
Rust items**. Their private helpers, assertions and temporary directories
stay in Rust. The entries below are the calls under test, including the
dependencies that still need their producer groups.

| Rust test module and calls | K replay interface | State and release |
| --- | --- | --- |
| preflight (34 tests), App::run, preflight, compile_path variants, reached_module_slices, package_admission_path, plan_digest, web_package_bindings | test_cli_preflight_cases_entry_*, cli_preflight (targets), cli_preflight_cases_order (local final ordering) | App owns the sources, declarations, symlinks and manifest through each command. Admission owns the ordered issues. The graph and target producers own resolution and saved packages. |
| preflight::regressions (21 tests), Manifest::read_diagnostics, compile_path_for_build, admit_saved_web_plan, saved_package_admission, publish_plan | test_cli_preflight_cases_regressions_*, cli_preflight, cli_publish_plan | Each App owns its journals and files. The publisher controls replacement and recovery. The test retains plan bytes through saved admission. |
| it::miswiring (18 tests), compile, compile_warned, compile_path_all_warned | test_cli_preflight_cases_miswiring_*, cli_compile_begin and cli_compile_resume, cs_lex | The harness owns each source and image path. A turn owns pending compilation and releases scratch after checking ordered warnings or errors. |
| it::refusal_remedies (12 tests), compile and compile_path_source_all | test_cli_preflight_cases_refusal_remedies_*, cli_compile_begin and cli_compile_resume, cs_lex | Each call takes a fresh loan. The driver must preserve first versus all errors, spans, messages and encoded plans. |

Shared layouts come from the lead. Keep the local ordering operation
separate so the targets group can replace it without changing the oracle.
The caller lends diagnostic fields and output storage. K selects the
permutation and unique prefix. On success the caller releases duplicates
and takes retained rows in published order. All scratch dies per call.

Run `./check.sh` with RUST_TREE set to the pinned checkout in the port
environment. Use `./check.sh bench` for the isolated ordering workload.
Compare identical batches of already materialized diagnostics in
alternating order after warmup. Retain raw pairs, a Rust repeat and
memory cost. A median time ratio alone cannot establish parity.

## How to reproduce

Run from this directory with the lane environment sourced. The check
uses LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN, EXACT3_PIN and the selected Rust toolchain. The build
uses Python 3, Cargo offline and locked, rustc, kmutate and Node. All
generated source, logs, bindings, products and copied trees go under
`$CARGO_TARGET_DIR/preflight_cases`. That directory also receives
`evidence.json` and `baseline.json`. The files linked below are
committed snapshots. The commands leave the checkout unchanged.

* `./check.sh k` stages the shared layouts, compile call and diagnostic
  modules and the publisher's two joins. It verifies the base snapshot
  and uses the syntax lexer in sources.txt order. K tests read
  [stored vectors](oracle/vectors.jsonl) without an Exact3 Rust tree.
* `./check.sh` also rebuilds the stock capture and runs the 85 original
  tests and exact-agent-mcp. It requires the fresh stock corpus to
  match the committed bytes. It installs adapters into a scratch tree,
  checks generated binding calls, repeats both suites, compares the
  captured replies and runs native, sanitizer, Pilot and Wasm checks.
  A matching stock failure is still a failure in the suite report and
  precludes a green integrated claim. See [evidence](evidence.json)
  and [report](REPORT.md) for the extent actually run.
* `./check.sh bench` writes [paired samples](baseline.json) and reports
  elapsed nanoseconds for the ordering comparison. It uses the first
  slice's [fixed inputs](oracle/order.jsonl).

## Runtime checks

Each [probe](oracle/probes.py) runs one passing case three times.
The adapted run must reach the named binding and pass. The unmodified
Rust build must produce the same passing answer while failing the
binding check. Finally, the harness replaces one return value after
the real K call and requires that test to fail. The trace distinguishes
plain and warned compilation even though they call the same K entry.
The two builds share the test sources. Only the scratch binding
enables tracing and fault injection.

The [seeded generator](oracle/generated.rs) compares native K against
the Rust [packed decoder](oracle/reference.rs), serde_json and the
stock Contract lexer. It checks one million inputs per entry. It
exercises empty strings, duplicated rows, truncated lengths, short
loans, all byte values, invalid UTF-8, escapes, nested containers,
multiline tokens, indentation and malformed input. The reference for
the transport checks the byte format. The captured Rust diagnostics
independently establish the meaning of the five sort fields.

## What is compared

The capture target instruments copies of the four test modules and
executes their assertions against the ordinary library and binary.
The separate suite runs use unmodified tests. The stock template
assertion panics on a successful compile. A separate capture test runs
the five examples after that assertion, preserving the original failure.

The JSONL rows retain source bytes, token tags and coordinates or the
first lexer refusal, CLI arguments, selected files and replies, ordered
diagnostics, warnings, plan digests and publication inputs. Paths use
stable placeholders. Repeated identical lexical and JSON projections
are compared once per distinct input. K replays those projections plus
ordered unique diagnostic indices for shuffled or reversed rows with
ties. Each projection has its own result comparison. Manifest JSON is
compared with serde_json Value serialization. Schema, package and
application semantics still depend on Rust. Some filesystem behavior
is visible only to the unmodified suite.

The native experiment replaces the lexical pass through the syntax
group's adapter and the publication cursor through the publish group's
adapter. It replaces the final sort and dedup in admit_document,
dispatch for compile and compile_warned, and the path warning sort.
The scratch adapter retains Rust path decomposition, string storage,
producer callbacks, rank computation and plan construction. K indices
are valid for this one call and each adapter releases temporary storage
after rebuilding the answer. The ABI is limited to u32 extents.

No adapter, vector generator or borrowed implementation counts as new
ported source. See [coverage](coverage.csv) for the four physical counts.

The local harness comprises 1,304 physical lines of Rust, Python, K test
helpers and JavaScript under oracle, plus 101 lines in oracle/adapter
and the eight-line check.sh. The syntax and publish adapter sources
are staged from their owner directories. Vectors, generated code and
the borrowed vendor tree are excluded from those counts.
