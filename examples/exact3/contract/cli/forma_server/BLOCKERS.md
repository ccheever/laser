# Forma server

## Producer boundaries

- contract/cli/src/forma_serve.rs, 1,436 assigned lines, partial.
  Missing capability is a retained checked snapshot from cli_recheck.
  Without it the write verdict cannot be tied to the exact walk the
  read used. Run python3 -B repro/providers.py for repro/server.lsrk.
  Laser reports LSR0203, module provider does not export cli_recheck.
  This is a missing producer. The line count is the size of the file
  held at partial, including the K sections that already run.

The watch and view groups currently publish only assignment ledgers.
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
interrupted checks. Three npm checks exceeded the 60-second gate
during reference checking, which passed separately.

## Remaining scope

Six cases call library APIs outside these binary modules. A separate
replay now routes three designs through the K parser to the Rust
checker. Three tests need the importer and compiler and two need
the complete package slot chains. The adapted
binary still uses Rust for loader and compiler results, per-method
JSON, snapshots, locks and pending journal validation.
The K command and SVG path routines cover ordinary Unix paths. Ordering
of unusual path spellings and segmentation beyond a u32 packet remain
outside the verified subset. The median reader ratio is 1.99 times
Rust. Retain Rust pending integrated optimization and remeasurement.
