# Input audit response

The reviewed tree had eight executable K files. This tree has ten,
including command_store.lsrk and storage.lsrk. All seven assigned Rust
paths have a single coverage row here. gesture_commit.rs is now
`complete`. Five production paths keep a named Rust remainder and stay
`partial`. The group claims rung 2. Every number below comes from
evidence.json, written by one full `./check.sh record input.lsrk
input_scroll.lsrk` on compiler 3214567e (Linux x86-64), rerun as `./check.sh record
input_scroll.lsrk` after the covered-header seam. See [the
report](REPORT.md) for the stock failures and [the transfer
list](NOTES.md) for the owners still needed from the engine.

## F1. Mounted height eligibility (row raised to complete)

The old adapter collapsed column absence, type and the empty name to a
decision code. It compared IDs and visited every ancestor. The new
adapter passes presence, the four schema kinds as their ordinals and
raw UTF-8 bytes. Each of the three decisions the coordinator named is
now K's:

* The empty-name refusal: `length==0` in ce_input_height_release_allowed.
* The three-way match on the carried HeightDragFor column: K receives
  presence and the kind ordinal, then accepts absence and refuses
  every kind but Str.
* The ID comparison: ce_input_height_row compares equal-length names
  in parts of up to 4,096 bytes.

K also drives the parent walk. It keeps a six-word cursor (handle,
current key, owner presence, owner key, name length, byte offset),
refuses invalid rows and a second matching owner, and asks for each
next key. The bridge only reads the slot K names, or the owner's style
once K asks for it. It maps Rust enum variants to ordinals and
decides nothing. The walk now stops at the first failing row, as the
original does. coverage.csv marks the row `complete` and says what the
bridge still does.

Checks: the eleven stock height traces replay in K, including every
requested parent key. Private tests cover missing mounts, layout and
column cases, every non-string kind, empty strings, byte mismatches,
embedded NUL, split reads past the 32-bit offset, slot zero, generation
changes, duplicate owners and height boundaries. At rung 3 the
generated controls force ce_input_height_release_allowed,
ce_input_height_row and ce_input_height_style in turn. Each forced
answer fails named_height_releases_require_one_eligible_mounted_ancestor.

## F2. Joined source identity

The check hashes the source it actually builds: the group, the shared
types and the selected sibling providers. Before building, it compares
that hash and both pins with the committed evidence and receiver entry.
A stale evidence file fails with `stale source_sha256`. Use
`./check.sh record` to replace an out-of-date identity. The current
evidence names b74e5e62…d6d8 at top level and in the receiver stage.
After integration the check confirms that the joined and replay
sources did not change during the run. A failed run leaves the
previous evidence file intact.

## F3. Live fault replay

Every full check runs kmutate on all ten implementations. Each run
starts with an unchanged control. Each changed copy then runs the
transitive slice of tests that reaches the changed definition. The
source position, class, replacement and original line must match the
committed manifest unless the file is named for regeneration. No result
is read from disk. In this run 400 of 400 faults were refused: 388 by a
failing K test and 12 by the compiler.

This pass found two stale manifests. input.lsrk and input_scroll.lsrk
had changed after their faults were drawn, so the identity check would
have failed. Both were sampled again on 3214567e. The new input.lsrk
sample includes `if accept(op):` replaced by `false`. K rejects that
program because a function parameter must be called in its body
(LSR0105). The harness used to accept only the `..<=` loop token as a
compile refusal, so it stopped. It now also accepts an LSR0105 refusal
that names a `fn(` parameter of the mutant. Both kinds count as
`compile_rejected`. Any other compile error, missing test, timeout or
survivor fails the run.

## F4. Oversized values

The regression came first: at 4,294,967,296 bytes the old binding
trapped with OverflowTrap for kind 11, while the original parser
returned None. The binding now receives the u64 length and a first
part of at most 256 bytes. K refuses every longer value without
touching the result buffer. oracle/large.rs builds real contiguous
slices of 2^32−1, 2^32 and 2^32+1 bytes for kinds 9 and 11. All six
refuse, matching Rust, and leave the thirteen result words unchanged
(`large_gestures: 6`). The height ABI takes one row and the six-word
cursor, so no flattened ancestor buffer remains to overflow.

## F5. SDK selection and checkout portability

check.sh and every script it calls take tools, trees and caches from
the environment (LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, CARGO_TARGET_DIR, LASER_CACHE_DIR, kmutate on PATH). No
lane or absolute path appears in them. On Darwin an explicit SDKROOT
wins. Otherwise check.sh looks next to the xcrun SDK for MacOSX26.sdk
or MacOSX26.5.sdk, the versions the reviewer verified. I ran on Linux
x86-64 only. The Darwin linker workaround and the arm64 zero-tie rule
still need a run on a Mac.

## What 31 reviews found most often

1. **R9 per adapter entry.** The 30 hand-picked binding probes are gone.
   oracle/bindings.py hooks every generated K entry in the installed
   binding file (188 after the covered-header seam). One traced control run of 28 test binaries
   records which tests reach each entry: the library and the six
   native-only targets under exact_native, the library and 19
   integration targets in the default build, and exact-engine-worker.
   Each of the 122 reached entries is forced to return zero, then one,
   without calling K. A reaching test must fail on a value. Five
   entries survived the first run, because stock tests reach them but
   never observe their result:
   * ce_input_field_flags
   * ce_input_is_literal
   * ce_input_render_reorder
   * commands::host::bind
   * holds::host::refused

   Four new probes in oracle/control_probe.rs close them. They cover
   field policy bits, a Return on a refused revision, host commands
   bound to a refused revision, and published reorder strings. Each
   passes on stock (stock_control, 5 of 5) before it is trusted. Now
   122 of 122 are refused. 14 adapter call sites are reached by no
   engine test: host command arguments, key receivers, alert and href
   targets, and intrinsic image sizes. evidence.json lists them under
   `unreached_adapter_calls`. Their K bodies still face the rung 2
   replay and the 135 Wasm early-return checks.
2. **R13 by content.** The three vendored base files equal snapshot 007
   byte for byte. STALE-BASE.tsv has no line for this directory.
3. **R12 limits.** F4 above. No adapter buffer grows by doubling.
4. **R12 overflow setting.** A search of the six source files finds no
   wrapping or overflowing operation. Two operations saturate
   (input_scroll.rs:296, reorder.rs:393). The plain integer sums are
   turn indices (a u64 count plus a length) and a string capacity.
   None of them can reach its limit, so no answer here depends on
   `overflow-checks`.
5. **R4 zero ties.** The scroll and control clamps take the target's
   tie rule as an argument. A generated test exercises each rule. On
   this machine an optimized `rustc -O` probe of the four signed-zero
   pairs checks K against Rust. NaN results compare by class and every
   other float by bits.
6. **Cached mutation results.** None are replayed. See F3.
7. **The check can pass.** Stock failures are compared by test name and
   diagnostic. The six native-only targets now include native_views,
   pull_to_refresh and scroll_edge, which no stage ran before. Stock
   and integrated both fail the same two tests, both from the pinned
   contract compiler. The default build fails only the contract
   fixture, in both. The check then exits 0 with `passed: false`.

## Not closed

* Five production files stay `partial`: Session dispatch, reader and
  publication access, mutable Turn payloads and platform effects are
  still Rust's. coverage.csv names each remainder.
* Rung 3 stays blocked by the stock contract fixture (E0063) and two
  contract-compiler format-7 refusals.
* The full check ran on Linux x86-64 only.
* A load-sensitive worker test
  (`queued_payload_destruction_leaves_terminal_mailbox_readable`, a
  5 ms bound) failed once while a second build shared the machine. It
  passed 5 of 5 alone and 41 of 41 in the recorded run. It exercises
  no input code.
