# Forma server

## Producer boundaries

- contract/cli/src/forma_serve.rs, 1,436 assigned lines, partial.
  Missing capability is a retained checked snapshot from cli_recheck.
  Without it the write verdict cannot be tied to the exact walk the
  read used. Run python3 -B repro/providers.py for repro/server.lsrk.
  Laser reports LSR0203, module provider does not export cli_recheck.
  This is a missing producer. The line count is the size of the file
  held at partial, including the K sections that already run.

- contract/cli/src/forma.rs, 513 assigned lines, partial.
  Missing capability is the loaded parameter graph from cli_params_of_in.
  See repro/params.lsrk and the same providers.py command. The adjacent
  words module supplies name tests. It has no app loader, so the
  verifier reports LSR0203. See NOTES.md for the requested lease.

The watcher has only an assignment ledger. The view group supplies a
temporary-name helper.
Server::walk, Checker::known, scrub frames, describe, resolve, explain and
packaged asset responses have no K implementation in the CLI join. The
same is true of the app param and uses loader. A snapshot must refer to
the exact retained graph that supplied the params and package roots.
Synthetic examples cannot provide that graph. The editor and emitter
provide partial operations, without a whole CLI compile or row edit.
No change to the K compiler is requested for these producer gaps.

## Integration

At the Exact3 pin, cargo test --offline --locked --no-fail-fast -p contract
-p exact-agent-mcp -- --test-threads=2 exits 101 before replacing anything.
The it process overflows its stack. Running its missing tests separately
isolates stack_depth::deep_whens_fit_a_small_stack. The full reference
results and counts are in the group evidence.

## Friction

- repro/path_key.lsrk records the first path encoder. The diagnostic
  was "Lean certify gate failed on `path_key` (32 residual site(s))"
  and "See loops on K lines 14, 19, 32." Moving the component copy
  to cli_fs_normal with requires dst.len>0 proved the join. A diagnostic
  naming the missing invariant would help. The trial filename first
  gave "invalid native K module name: cli-test.lsrk". Use cli_test.
- The generated checker found "profile #23: "color(-\n-" [2, 1]
  BoundsTrap" in cli_generated.rs. eq_at requires the entire needle
  to fit. Checking the remaining length first fixed it. The split
  marker is now a permanent negative test. Consider a library
  starts_with helper for a suffix of unknown length.
- The path benchmark initially reported "E0277: can't compare &Vec
  with Vec" at path_bench.rs:26. Borrow both sides.
- The first diagnostics sweep left three changes alive. Two needed
  the exact eight-byte suffix and offset zero for a private helper.
  The third cannot distinguish zero from a negative byte count since
  base_digits never returns zero. Replay slow results explicitly in
  one Wasm module to distinguish startup delays from test failures.

- The first standalone parser join failed with "K line 492:
  [LSR0102] unknown K function `base_digits`". Adding number.lsrk
  alone reported "fields.lsrk: No such file or directory". Stage
  the existing base snapshot and import base_digits. This was a
  missing join dependency in the harness.

- In history_tests.lsrk lines 203 and 293, passing a literal to
  h.start positionally gave "expected start(name) with named values only".
  Use h.start(name: b"s"). An example with the label in the diagnostic
  would help. No syntax change requested.
- The first control for start also changed the setup for other methods.
  control.rs:66:9 reported "unmodified issue". Run each right-answer
  fault in its own process with only its own witness.
- The fast sweep reported "SURVIVED history.lsrk:126 `>` -> `>=`".
  A test-only initializer starts six issues below u64::MAX. Both
  matching columns now fail the boundary test. See oracle/last_receipt.json.
  At counter exhaustion K refuses another issue. Rust overflow depends
  on the build setting. No parity claim includes that state.

- The streaming test generator previously computed consumption as
  total minus a chunk-aligned position past EOF. Laser rejected the
  resulting literal with "[LSR0105] integer literal -2 does not fit
  `u32`". It now bounds the position by the input length. Keep the
  compiler rule. Reporting the generated test name would help.
- The request scanner needs three arrays for the pull state, unquoted
  bytes and next index. A scoped decoded string visitor could shorten
  this code. The request borrows no memory between effects and the
  current bounded scratch suffices. Try a library helper first.
- With a mutation removing the EOF break, the pull cursor stays at EOF.
  The first sweep had to terminate that mutant. The implementation now
  checks cursor progress as well. Keep runtime timeouts in the sweep.
- CLI paths and snapshot strings cross slice boundaries through a packed
  field directory or a separate offset and length pair. A borrowed list
  of byte windows would avoid packing. The current schema works for
  packets up to u32::MAX and needs segmentation above that length.

## Resolved process startup stall

An early adapted integration stopped at 40 passes. Its last messages were

    test forma_serve_contract::set_state_holds_its_edges has been running for over 60 seconds
    test forma_serve_contract::set_state_refuses_what_it_cannot_splice_and_a_linked_package has been running for over 60 seconds

Both child processes showed 0:00.00 CPU and 32 KiB RSS for over six
minutes. The same observation applied to the compiler version check,
clang -cc1 and the Node launch for npm. The standalone journal replay
passed 32 tests before the stall. The next attempt reported

    kmutate: the command does not pass on the unchanged copy (exit 1 after 240 s); nothing was seeded

Startup resumed. The complete runs now agree by test name including
the 117 failures, two ignores and one stack overflow. All 19 dependent
tests passed in both builds. See oracle/interruptions.json for the
interrupted checks. Four npm checks exceeded the 60-second gate during reference checking.
The latest timed out at 60.01 seconds. The same reference validator
passed separately on 337 documents and 2,477 references.

## Remaining scope

Six cases call library APIs outside these binary modules. A separate
replay now routes three designs through the K parser to the Rust
checker. Two timing cases use K to select chains from the supplied package
graph. The three import cases now consume K-parsed designs.
Rust retains import, edit and compilation. The adapted
binary still uses Rust for loader and compiler results, per-method
JSON, snapshots, locks and pending journal validation.
K now compares Unix path components, including redundant separators
and dot components. Segmentation beyond a u32 packet is still missing.
The median reader ratio is 1.99 times Rust. Retain Rust pending integrated optimization and remeasurement.
