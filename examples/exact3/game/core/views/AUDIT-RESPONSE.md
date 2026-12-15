# Views audit response

Run `./check.sh` with the environment in [README.md](README.md).
The two partial source rows stay partial. The [ledger](coverage.csv)
distinguishes integrated work from portable specializations.

## Audit on 9d7587d8

This section records the original findings and their reproduction.
For the current compiler, call sites, counts and remaining ownership
see [research.md](research.md) and [evidence.json](evidence.json).

### F1. Safe extent rounding (A12)

Three new RigTick rows use a unit extent. Two successive subtractions
of 2^-25 yield `0x3f800000`. Subtracting 2^-24 in either position with
the other inset zero yields `0x3f7fffff`. The reassociated scratch copy
returned the latter for the first case and failed the extent test on
native, ASan/UBSan and Pilot. The original passed. The regular check
now seeds A12 in [mutations.py](oracle/mutations.py). The review's other
survivor A7 is equivalent by the high-limb guard, as detailed in
[mutation-survivors.tsv](mutation-survivors.tsv).

### F2. Missing native calls (Q1a and Q1b)

[sites.tsv](oracle/adapter/sites.tsv) supplies the expected files and
multiplicities independently of the patched Rust. Replacing just height
by the original Rust expression yields one extent call instead of two.
Replacing both dimensions yields zero. [track.py](oracle/adapter/track.py)
seeds both substitutions and checks that the gate rejects each one.

The successful probe must return from K at each of 30 distinct source
locations across 27 entries, including both dimensions and all three
visit calls. The binding uses the caller's file and line after a
successful native return. Calls directly from the probe cannot fill a
missing site. All 30 were observed. Disabling any individual entry
with recording off caused a behavioral failure. A missing site alone
would fail the baseline with exit 43 and cannot pass as a refusal.
Five further processes suppress just one of the repeated calls. Each
extent and each visit failed separately with its sibling calls left
active. The receipt lists all 27 entry skips and five individual skips.
I also seeded a scratch height call that invokes K, discards the
result and uses the original Rust answer. All whole-entry checks
passed. Skipping height alone then exited normally, so the driver
rejected the change at `view.rs:638 gc_views_extent`.

### F3. NaN anchor words

The [README](README.md) now records that K canonicalizes stored NaNs to
`0x7fc00000`. Rust can retain their signs and payloads. The fixed
anchor test, generated coordinate comparisons and integrated probe use
NaN class for those inputs and exact words otherwise, including negative
zero and infinity.

### F4. Anchor limits and occupancy overflow

The old adapter narrowed total table and name lengths to u32. It now
lends pages of up to 256 rows and 65,536 bytes. Long names occupy
consecutive UTF-8 pieces. Each piece goes through K and the last
piece must end with the query. The same probe runs against original
Rust and the adapter. It checks 513 anchors, duplicates across pages,
empty and missing names, the exact byte limit and one beyond it, a
split multibyte boundary, a three-page name and mismatching tails.
This exercises page transitions without allocating a 4 GiB fixture.

The release overflow inference in the review differs from the observed
pinned build. `game/Cargo.toml` enables release overflow checks.
[The recorder](oracle/audit.rs) runs the original copy_audit body with
release Store. At 2^32 times 2^32 and at usize::MAX times 2^55,
Rust panics with `attempt to multiply with overflow`. K returns
0xfffffffe and the adapter raises that panic. A product equal to
u64::MAX, zero live rows and fewer than four pages all return normally.
Five recorded overflow rows check those results.

### F5. Workspace Bun

[The check](oracle/bun.sh) reads the supplied tree's packageManager,
honors BUN and otherwise tries the game's versioned installation before
PATH. It runs the game's pin module before building. An explicit
1.3.14 override failed immediately with the required 1.4.5 version
and the versioned executable path. The default selected 1.4.5.

### Partial sources

The live reframe key now goes through the portable K comparison.
Rust supplies the anchor Arc identity and lends geometry, revision and
settings. The debug presented revision goes through Frames' K predicate.
Both calls are subject to the location and skip tests above. Live game
values, mutable comparison and unwind, Looks application, typed frame
storage and projection effects still need producer implementations.
See [coverage.csv](coverage.csv) for the two partial rows.

### Additional checks

The updated rig sample initially accepted a shift change from `or`
to `and` and an inverted Boolean during key unpacking. The comparison
now varies each shift independently. The key test inspects every
decoded Boolean for both values. The repeat refused all 40 rig faults.
Across the nine files 435 of 439 changes were refused with no timeouts.
The remaining four are equivalent. A7 is recorded separately from
the sample. Views has no stale base copy in the coordinator inventory.

## Previous audit

### F1. Safe rectangle signed zero

The recorder now takes ten pairs of safe dimensions directly from
`Rig::step` after `Sim::view`, including a new view with width and
height `-0.0` and zero insets. Both Rust results were `0x00000000`.
The first new row is `extent 2147483648 0 0 0`. Before the K change
`test_gc_views_extent_0` failed on native, sanitized native and Pilot.
`gc_views_extent` now returns the subtraction only for positive results.
The replay compares result bits on all four targets. The integrated
probe also checks both axes and a positive rectangle.

### F2. Bypasses must change answers

The baseline requires every native entry during actual game operations,
before any direct probes. Missing coverage has its own exit code 43.
The instrumented binding records no calls in skip processes. The driver
requires exit 42 and the behavioral failure marker from a caught probe
failure for every zero-return bypass. Returning normally, timing out,
failing to launch or missing a coverage bit cannot pass that check.

The check first runs the public probe against unmodified Rust. It then
uses the same assertions with the adapter. The extra observations cover
missing and non-first anchors, lens refusal text, the mismatch look name,
two distinct ordered instances, overlay retry after a comparison panic,
wrong view and foreign history errors. The probe still checks a supported
lit scene and a successful transfer between identical saves. Additional
binding checks require both ordered audit findings and their metrics,
the retry decision and nonzero Tree tick and report actions. These
checks supplement the original Core and Camera suites. Those suites
alone do not detect every skip.

### F3. Surviving mutations

* M1 is reversed in the named faults. Restoring `>=` fails the F1 input.
* M8 now encounters three ordered instances starting at `u32::MAX - 1`.
  The replay checks every emitted ordinal and the next counter. Changing
  `current+%1` to `current+1` in the scratch source produced an overflow
  at 4294967296 in `test_gc_views_ordinal_wrap`. The in-suite fault holds
  the counter fixed so the negative test itself returns normally.
* M9 changes only `prove_scratch`. The key test also varies every other
  settings field individually. Dropping that comparison fails the test.

The additional file-by-file [sample](oracle/sample.tsv) uses
`oracle/mutate.sh` and the copied implementation under the Views root.
It found unchecked ready-attachment and installed-without-shot branches.
A truth table now exercises every combination for attachment, display
and predecessor. Other accepted changes hid one timestamp during
restore, retained a publication after a cut, forced camera replacement,
changed an initial shot flag or weakened a quaternion, size or safe
rectangle comparison. The new tests isolate those fields and check
a future step with both other clocks absent. See [research.md](research.md) for the runs and
[mutation-survivors.tsv](mutation-survivors.tsv) for equivalences.

The previous samples refused 435 of 439 changes without timeouts.
All 149 advance mutations and all 40 each in audit, lens, policy,
presentation, rig and view were refused. The four equivalent changes
are the integer conversion of signed zero, rejection with no space
for a channel header and two ways to copy zero log words.

### F4. Offline Cargo workspace

`oracle/workspace.py` projects the pinned game workspace in scratch
before either Cargo build. Both test packages retain their manifests
and all test files. The projection follows normal, build and target
dependencies plus the two roots' development dependencies. It retains
the original locked versions and checksums, including both syn versions.
Cargo checks the projected lock under `--offline --locked`. The isolated
Linux test cache contained only the selected registry entries and no
x11rb. Unmodified full-workspace metadata failed there on pollster.
The projection resolved in the same cache.
On Linux the original and reduced Cargo trees for both roots matched
including enabled features after normalizing checkout paths. The test registration command
still requires the game's pinned Bun. The initial fix read BUN or PATH. The workspace projection
uses Bun's TOML reader so Python 3.9 works without tomllib. macOS arm64
was unavailable for a native run.

### F5. Byte comparisons, overlay complexity and wasm

The anchor and save functions check lengths and ranges and use an
explicit loop for dynamic bytes. The fixed replay and five seeded
million-input differentials cover these operations. The replay now
uses the default wasm stack.

The portable overlay keeps sorted runs of declaration indices.
Duplicate detection uses binary searches. Each unique descriptor goes
through Looks with a single-descriptor loan. A sorted merge identifies
departures in old key order. Publication uses the existing Looks row
operations on a one-slot order and writes the final index once. For D
declarations and N old rows the departure pass is linear in D + N key
comparisons. Duplicate testing costs at most O(log²(D + 2)) per key.
The caller lends two u32 words per declaration for sorting. No sorted
suffix moves per insertion or deletion. The mixed overlay test checks
13 out-of-order declarations, duplicates, replacement, conflict-free
slot reuse, log counts, ordered releases and complete removal. The
cancellation test still requires atomic refusal on a short log.
The limit test retries with the original loans after shortening the
edit, order, row, log, index, retirement and free-slot buffers. It
also requires the correct duplicate and invalid-key refusal codes.

At that revision the integrated View used Rust's live Looks application,
typed rig storage, reframe equality and panic formatting. Presentation still
borrows Rust scopes and live frame effects. These limits remain in
[coverage.csv](coverage.csv) and [NOTES.md](NOTES.md).
