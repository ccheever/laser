# Response to the independent audit of game/android

The audit reviewed 9103dc16d5 with Laser 3214567e. It reported no
wrong result and could not reproduce any Rust comparisons. The results
below are from this lane. No independent confirmation or rung 3 is claimed.

## 1. Offline dependencies and reproducibility

The reviewer's Cargo cache lacked allocator-api2 0.2.22. The pinned
command `cargo build --offline --locked --features readings -p exact-game-android`
succeeded here with a fresh target directory. There was no dependency
downgrade or network fallback. A cache containing the locked crates is
still necessary. Library filenames come from Cargo's JSON artifact stream.

The runner now supplies private output defaults if only the common
environment was sourced. It accepts RUST_TREE or EXACT3_BASE and disables
release LTO for direct rustc consumers. The Wasm compiler launcher uses
the environment without opening a lane script. The Rust Vulkan module
is target gated. Hosts without that module still replay its committed
K vectors and record the missing native comparison. On macOS a missing
Wasm linker is reported separately. Both Wasm verification and execution
ran here. A separate K-only run with both Rust tree variables unset passed.

The 33 parent paths occur once. The adjacent tables list
surface/src/lib.rs and both surface-ffi/src/lib.rs and
surface-ffi/src/aaudio.rs. No sibling files were changed. The vendor
stage checked the contents of all vendored files, including fields,
number and text against the newest base snapshot, 007.

## 2. Saturating audio counters

I reproduced m8 on the old audio replay. Calling the saturating helper
alone did not catch a mutation bypassing it at the call site. Three
additional 23-byte records seed both counters at MAX−2, MAX−1 and MAX.
An active stream disconnects and reopening fails. The oracle compiles
the original audio module body verbatim in a private fixture so the
fixture can seed both fields, then calls poll_at and observes the two
public counters and retry delay. The mixed arm uses the adapter with
the same initial state. The K replay drives requests 4, 9, 12, 5 and 15,
checking both full-width results. Plain addition at either increment
now fails the replay at MAX.

The check includes m1, m2, m4–m9 and the analogous failure-counter fault.
Changing the clamp to `>2001` in m3 is equivalent. Its input has just
been doubled and cannot equal the odd number 2001. The proof is recorded
in mutation-survivors.tsv. The two changed replay groups were swept with
kmutate --fast, at most 40 faults and one job. All unchanged campaigns
retain their original reports and pins. The added replay lock also
checks joined inputs, shared types and the functions driving each replay.

## 3. Run-time comparisons for the three patterns

* For ga_choose, 154 additional registration comparisons include empty,
  NUL, Unicode, shorter and longer names and every single-character
  mismatch position. Both byte slices come from runtime arguments.
  Rust chosen supplies the expected result. The separate million-query
  grammar comparison also runs.
* For ga_header, one million generated headers, mutations and truncated
  inputs go to the unmodified private parse_header body from save.rs.
  The check compares both decoded u64 fields and rejection.
* For ga_facts, the Rust holder conversion now faces 295,044 inputs
  including every side length from 1 to 8192 at neighboring f32 scales.
  The oracle initially did not recognize the real round-trip refusal at
  the minimum normal density. For example, [1,8192] recovers [1,4].
  Eight new replay rows exercise both axes at 3, 4, 5 and 8192 pixels.
  The accepted and refused results matched. NaN results in the float
  edge harness compare by class. Other results compare by bits.

## 4. Holder refusal text

The Rust shim still maps status tags to public diagnostic strings and
uses f32 Display. It now obtains the failed round trip from the vendored
K gh_pixels binding instead of calling the Rust ViewFacts method.
The native comparison checks complete error strings against the
unmodified public Rust function, including the status 4 message.

## Adapter checks

The key shim materializes the constant table from K bytes. All queries
call ga_key. The public probes compile the actual shims for every complete
file. They challenge the observed answer after the K call as well as a
skipped call. Private protocol observations elsewhere cannot certify
the entire public API of the mixed files.

## Local evidence for the audit fixes

On x86_64 Linux the audit rerun exercised 4,373 committed rows, 4,357
mixed library rows and 16 command cases. The three K modes and Wasm
each passed 40 tests. For each target Lean reported 200 functions, 564
approved sites and 390 residual sites. Both mixed Cargo configurations
reported 179 passes, including 80 early returns without Vulkan. Neither
Android-only dependent executed tests. Shader writing stopped at the
missing spirv-val tool. The replay refused 29 targeted substitutions.
The archive covered 694 faults across 20 files, including eight
equivalents. The skip and answer probes covered 67 bindings, eight
through public shims. The evidence file tracks the latest full run
including subsequent port work.

## Follow-up on the partial pump

After commit 329527ae00, ga_batch took over the input drain, lifecycle
ordering, pressure transitions and notice reservations. The same 288
stock dispatch records now exercise it directly. The pump remains
partial because leases, atomic wake and release, callbacks and the
mount loop still use Rust.

The new full run kept all 4,373 rows and both sets of 179 Cargo passes.
Test name multisets and the 80 device skips matched fresh stock runs.
K and Wasm passed 44 tests each. Both widths verified 201 functions,
with 570 approved sites and 395 residual. All 30 targeted faults and
all 68 binding skips and substitutions were caught. Across 21 files,
725 of 734 sampled faults were refused and nine were equivalent.
See [research.md](research.md) for the initial lifecycle survivors,
the resolved build failure and remaining host limits.
