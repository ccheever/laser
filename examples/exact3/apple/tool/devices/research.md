# Device port observations

The first checkpoint covers interactive launch PID extraction. The
36 Rust answers include both embedded test inputs, last-colon precedence,
reverse fallback, unsigned bounds, whitespace and 16 seeded lines. K
borrows a byte window and uses base 006 for UTF-8, whitespace and decimal
parsing. It allocates one local word for conversion. No host calls.

The rule for the first timing baseline is the median wall time for
360,000 calls, with six alternating process pairs, identical ordered
input and a checked sum. See oracle/baseline.json. Rust took 14.05 ms
and K 40.12 ms. Peak process RSS was 1,982,464 and 1,998,848 bytes
respectively. The native Rust benchmark compiles the exact original
function at -O. K includes the ABI call and text validation. The
measurement includes process noise, lacks a noise control and says
nothing about an integrated simulator launch. Retain shipping Rust.

A first harvest failed with JSONDecodeError on U+0085 because Python
splitlines treated data as a line terminator. Splitting on LF keeps that
case intact. The three native arms and Node's Wasm runtime then agreed.

The second checkpoint uses base 006 pull and unquote. K allocates an
arena for the decoded text and a preorder token arena, resolving the
last duplicate member. The bytes survive until the complete pin result
or diagnostic is copied. Record zero is missing. Rust owns test input
construction. All 80 vectors passed per target and 12 single changes
were refused. The booted override needs a separate private-method test.
The native archive includes the base modules in the Lean counts.

Selection uses a stable index order and caller-borrowed id sets. Every
source candidate retains its input ordinal. The first exact UDID is
resolved before sorting. Ambiguity returns every booted candidate even
if the tie involved a smaller installed subset. The ABI uses JSON only
to marshal Rust rows. K parses raw inventory before any filtering, and
also owns encoding of returned rows. Arena-backed ranges refer to
decoded strings, so escaped spellings compare by value.

The first adapter ran 9 module tests, 25 pool tests and 13 enabled
simulator integration tests. Of the 24 ignored tests in the binary,
several own real devices. The first full library pass had three failures.
Git metadata was absent in scratch, the canvas build saw both original
and copied package paths in one Cargo target, and Swift exceeded its
ceiling by 66 lines. The next pass initializes a private Git repository
and separates the linked target. No source ceiling was changed.

The private-method harness compiles the unchanged booted validator,
event receiver and signed launch parser from the pin in its example.
App event decoding, ordered message precedence and deadline failure
are distinct from the operating system's channel. The press and
qualification helpers are compared using their own test bodies, with
captures at the comparison boundary. These test-only readers cover
the fixture shapes in this pin. They are not general substitutes for
the Notes comparison, diagnostic address normalization or TOML parsing.

With separate targets the nine unit inputs ran again, including the real
stopped child through at_simctl_wait. The unmodified reference alone
also fails ratchets_tests.rs:119, reporting 23,066 Swift lines against
a ceiling of 23,000. The first dependent suite failed the replacement
compile diagnostic at resident_tests.rs:723. Its 25 pool tests passed.

## Evidence and limits

The final run adds two attempts from reader.rs. The stock Apple session
applies an initial revision, then applies or deliberately accepts the
wrong base. The oracle records each comparison operand at the Apple
boundary, including absent entries, all per-node side tables and the
acceptance bit. It checks that Debug text equality equals typed equality
on each captured pair. K walks 130 triples per attempt and emits the
ordered mismatches. The ordinary path has none. The seeded path differs
on the header, two names, one text and acceptance. The scene producer,
the native Apple reader and their FFI remain Rust test dependencies.
This is a replay of the comparison, not a replacement for those crates.

Both enabled cases directly in simulator.rs are recorded. Four label
trees carry the original contract source. The pairing case includes
the call order, sample values, median and spread for each arm and their
difference. These finite inputs do not exercise total ordering of NaNs.
The file still has no rung because the two ignored cases did not run.
The ignored navigation case at line 422 unconditionally panics.

The Rust comparison harness compiles the unchanged tool as a library.
It copies private methods into a separate example when a public caller
would require a device. Tests requiring the actual platform stay in
the simulator binary. A second harness runs public calls under a closed
PATH, records each xcrun argument and compares results and error strings
on stock and linked builds. It exercises creation, borrowing, startup,
cleanup failures, a failed first and second boot, restart, reinstallation,
tree validation, event delivery, file leases and human discovery. The
temporary workspace prefix in screenshot paths is normalized. No
platform state or live UI success is inferred from those traces.

The first library run also reported “fatal: not a git repository” at
build/prebuilt_tests.rs:261 and “package collision in the lockfile:
packages exact-canvas v0.1.0” at build/resident.rs:474. Both cleared
in the isolated Git and Cargo workspaces. The Swift failure remained.
No test, ledger or source in the reference tree was changed.

The mutation survey samples four faults per implementation file.
Its baseline and changed programs use development Wasm and the same
assertions as the native comparison. This is a sample. Earlier runs
accepted changes to pin matching, terminal jobs, short buffers, pool
framing, equality at deadlines, the release filename, stream arguments
and candidate ordering. The added cases include empty process slots,
long queries, equal numeric versions in both runtime-key orders and the
third argument in an interactive launch. The hand-picked faults are
separate. A compile failure does not count as a refused hand-picked fault.

Local K helpers cover serde_json-style member lookup and diagnostics,
ordered set lookup, stable candidate ordering, version segments, argument
framing and lease JSON. Base 006 supplies UTF-8, whitespace, number
conversion, quoting, unquoting and JSON pulling. The private device
records stay in the joined group. The public human simulator record
imports directly with compiler 335a4d45. Rust still owns OS-level I/O,
some formatting and staging, type conversion, collection storage across
calls, thread creation and the build product boundary. The continuation
tests cover stale completions and cancellation without inducing an OS
race. Synthetic error traces cannot settle every real cleanup failure,
every serde_json diagnostic or all out-of-memory paths.

A concurrent stock resident control stopped at resident_tests.rs:690
with “development host input .../apple/tool/examples/device_private.inc
changed during rebuild; retry open ios”. Regenerating the scratch
examples while the development product was building invalidated the
input stamp. The default run completes all writes to the examples before
starting either resident suite. It retains the control results separately.

In a separate empty output directory with RUST_TREE pointing to a
nonexistent location, both the standalone library build and the
three-arm replay of 215 checks passed. The seven borrowed modules
compared byte-for-byte with the lead's base 006 files. The frozen
declaration file still hashes to the value in PLAN.md.

## Final run

The 194 vectors and 21 state checks passed on all three Laser arms
and Wasm. Both builds of the 19 command scenarios agreed across 123
requests. The 45 explicit mutations and all 56 sampled changes were
refused. The linked device, pool and simulator binary checks passed
9, 25 and 13 cases respectively. The simulator binary retained 24
ignores. The Apple library had 424 passes, 43 ignores and one Swift
ceiling failure. The iOS library had 44 passes, 38 ignores and one
missing-design diagnostic failure. Both stock controls failed at the
same lines with the same errors. The default check returned 1.
