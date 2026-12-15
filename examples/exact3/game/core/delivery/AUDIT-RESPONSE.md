# Delivery response to the independent audit

This covers the six Rust paths assigned to Delivery. The original
all-complete claim is withdrawn. [Coverage](coverage.csv) assigns
Outbox 289 lines at rung 2, partial. The other five rows account for
791 lines at rung 3. The second audit at f871cbfb9
confirmed the six rows, including complete chance and compact sections.
Its verdict was **verified with gaps**. The changes below are local
follow-up. The independent audit loop is closed.

## G1. Decode-only fallback escaped the bypass probe

Before the fix I kept compression in K and replaced decompression
with the pinned Rust body. The old probe exited successfully with
“24 skipped K calls rejected”. Compression triggered every shared
fault before the probe could test decompression.

[skip.py](oracle/adapter/skip.py) now tests the arguments on each call.
It suppresses the initial encode loan, initial decode loan and decode
retry independently. It also separates both directions of section
append and both row types during open and projection. A skipped call
must emit its own marker and return Fail(931). A different crash fails
the check.

[The directional test](oracle/adapter/directions.py) runs a block of
1,048,577 bytes with both K methods and with each method replaced in
turn by the actual Rust implementation. All three must produce the
same bytes. Each of the five directional faults must fire with K in
that direction and go undetected only with the deliberate substitution
in that direction. The integrated example separately requires every
fault to fire. The receipt lists the five controls and each skipped
call. I repeated Q1-B with the integrated scratch crate. All 131 public
comparisons passed, then skip.py exited 1 at gc_delivery_loan:decompress.
Restoring K gave 131 matches and 69 rejected skips.

The independent reviewer also refused all eight new mutations
and passed 21 suites including 1,250,000 generated comparisons.

## E20. Nested zero-width growing lists

The reviewer identified a debug panic in the partial Outbox path.
I added [the nested cases](oracle/adapter/probe.rs) in 8de4623cb
before changing the adapter. Option<Vec<()>> reproduced the assertion
at data/src/lib.rs:370. `Vec<[u8; 0]>` and deeper wrappers
exercise the same problem. The old exception for Vec<()> could not
cover arbitrary nested types.

The integrated adapter now installs [a reader](oracle/adapter/reader.py)
only for Message::value and Cue::value. Neither method builds a Shape.
[cursor.lsrk](cursor.lsrk) uses game/data to read individual fields
and checks lengths, capacities, progress and finish. The probe includes
a custom decoder whose shape method panics, a nested section, recovery
after a rejected bool and truncated input at every byte. K tests cover
the cursor and error positions, including malformed UTF-8 before a
capacity error. Each public reader has 21 individual skip checks.
[The differential](oracle/cursor.rs) compares one million field reads
per entry with unmodified Rust including offsets after refusal.

The auditor's machine lacked pinned Bun and had a native macOS TAPI
linker incompatibility. These were host constraints. The normal check
still requires the pinned Bun registration test, native and Wasm builds.


## F1. Typed values beyond 64 levels

I added Rust vectors for 64 and 65 Option layers before the fix.
In db0f55610 the old reader failed cases 30, 32, 33 and 34 on all
three native arms. Case 30 is E27b, the single byte 00 for O65<u8>.
Rust returned Ok(None). The old K declaration decoder rejected the
65th layer even though the payload stopped at the first layer.

[values.lsrk](values.lsrk) now reads one declaration node at a time,
using the caller's schema storage for parent links and pending work.
It uses the ordinary game/data node grammar without imposing the
saved schema's depth limit on a typed read. The payload traversal
also uses those links. A short loan returns code 8. No fixed local
array or increased nesting constant stands in for the input size.

[The recorder](oracle/record.rs) compares Message and Cue results.
[The public probe](oracle/adapter/probe.rs) compares actual typed
values and errors, including None, 65 Some tags, missing leaf and
invalid final tag. The depth mutation reintroduces the limit.
The generated native comparison also covers nested options.
The wire Shape parser keeps its separate limit.

## F2. Remaining Rust in Outbox

[The adapter](oracle/adapter/outbox.rs) no longer calls data::decode
for take, messages or cues. K projects tick, source, kind, ordinal,
topic and payload spans from admitted rows. Rust copies spans into
the declared host records, including conversion of the validated
topic to String. Restore, retained lists, snapshots, digest and
transfer order are checked by the private tests, generated streams,
[entry probe](oracle/adapter/entries.rs) and fixture traces.

The generic methods still use T::decode to request fields and construct
T. K supplies the byte operations and their outcomes. The Rust reader
retains a safe local dispatch function. No function pointer crosses
the K ABI. Rust supplies Data derives, enum projection, physical Vec
storage, the lifetime Rc and the FNV used during const evaluation.
Runtime CueKind calls go to K. Only the isolated declaration bridge
uses RUSTC_BOOTSTRAP=gc_names. The [receipt](evidence.json) excludes
Outbox from the rung 3 list. The independent schema path still has
its original vectors, generated comparison and depth mutations.

## F3. Initial allocation and compact save constants

The initial four-byte 00 00 00 10 test failed before the fix in
db0f55610. [loan.lsrk](loan.lsrk) caps a decode's first allocation
at 1 MiB. The base decoder validates the full block on a short
loan. Only its valid-but-full result requests an exact retry.
[Delivery's LZ adapter](oracle/adapter/lz.rs) replaces the shared
one in the disposable tree and restores pub(crate) const MIN_BYTES
at 512. No change was made to the reference crate.

* [K boundary tests](oracle/base_cases.lsrk) cover one below, at
  and one above 1 MiB, the maximum and the first invalid header.
* [The native comparison](oracle/grammar.rs) inspects actual retained
  Vec capacity for E14. The result has capacity 1,048,576, length
  zero and Invalid at 4. A valid 1,048,577-byte input compresses
  and round trips through the integrated adapter.
* The lead adopted the same LZ adapter in the merge at 2cd2451f3.
  The combined adapter script checks byte equality with Delivery.

## F4. Duplicate rows in the lead aggregate

The authoritative six rows are in this group's coverage.csv. The
[receipt writer](oracle/evidence.py) checks that GROUPS.tsv assigns
each path to Delivery alone and that neither the parent nor another group ledger repeats them. The new lead generator uses PLAN.md as its input.
Running python3 ../oracle/ledger.py --groups into scratch produces
one row per path, including the corrected Outbox sources and status.

Resolved in the lead ledger by f871cbfb9. The checked-in parent
coverage.csv no longer repeats the group's rows. The second audit
found no duplicate claims.

## F5. Vendor copies

I removed the unused vendor/game/data/types.lsrk. The codec and
shape files now include the missing upstream helpers. Direct cmp
against ../../data passed for codec, shape and fixed. The two
projected records remain in the standalone join. The lead's
base/data.join still takes its reader, codec and shape from these
paths once.

## F6. Portability, counts and generated inputs

* [Bun selection](oracle/bun.sh) reads packageManager from the Rust
  checkout. It checks BUN, the matching version under HOME and PATH
  before running registration. A smoke test with the wrong executable
  first on PATH selected the installed 1.4.5.
* [check.sh](check.sh) uses the environment pins throughout the run.
  It no longer compares them with mutable coordinator files at exit.
  The Cargo artifact search paths come from compiler messages. The
  production join uses committed K alone.
* The receipt compares observed fixture names and totals on both
  sides, reads public comparison records and reports counts from
  Cargo. The expected trace set comes from the stock test names,
  excluding Garden and the named pre-emission capability refusal.
* [grammar.rs](oracle/grammar.rs) compares one million seeded inputs
  per entry or mode for LZ, opened messages, opened cues, message
  values, cue values, both field readers, cue naming and roll-key text. The seed and each
  accepted and refused count appear under generated_native. The
  oracle is the original Rust crate and its unmodified private LZ
  module. The comparison includes bytes, fields, scalar bits,
  lengths, error variants, offsets and public error text.
* [The bypass probe](oracle/adapter/skip.py) makes each of 24 active
  K bindings return early in a separate process. It requires a
  successful normal probe and the specific observed failure in
  every suppressed run. An unused binding fails the check.
  The first clean run exposed a probe function during the normal
  Cargo suites, which correctly failed two public API inventories.
  [probe.py](oracle/adapter/probe.py) now installs that function in
  scratch only after the normal and traced suites finish. It restores
  the scratch sources after the separate example exits.
* The separate [mutation receipt](oracle/sweep.json) includes all
  Delivery implementation files and the shared chance, clock,
  compression, section and Garden implementations. The 18 survivors
  out of 467 trials have [individual explanations](mutation-survivors.tsv).
  The 449 refusals can include compile failures, traps and exhausted
  CPU limits. The targeted check additionally requires named runtime
  test failures. All nine reviewer mutations were already refused.

See [README.md](README.md) for reproduction and [research.md](research.md)
for verification, timing and remaining host boundaries.
