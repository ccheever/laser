# Response to the audit of 31a620780c

The independent Linux x86-64 audit confirmed lib, kind, hooks and tier.
The changes below address all three findings. The seven incomplete
source files retain their partial status. The earlier response follows
for provenance.

## 1. Stale shared math

The unmodified check stopped at the shader_fns.lsrk byte comparison.
Commit da5ffe0828 replaces that file with the upstream game/math copy.
The join supplies the GM_RIGHT_TIE configuration bit used by the shared
min and max operations. The check still compares every vendor file
against its upstream source and the license against the latest base
snapshot. STALE-BASE.tsv listed no file for this crate.

## 2. Sign of a mixed-zero union

The regression commit ddb95e873a contains the test for audit row 32868.
With the right-operand configuration, the earlier implementation gave
three 0x80000000 low words. Rust on the audit host gave three zero words.
The new test failed on optimized native, sanitizer and Pilot before
the implementation change.

Commit 9dce48a900 removes the two local extrema implementations.
The shared K operations choose the right operand on x86-64 and use
negative zero for the minimum and positive zero for the maximum on
arm64. Clang's target supplies the same single data bit for the
native and Wasm builds. Both tiers generate their own zero.bin streams
from the unmodified union in the Cargo test profile. Both orders of
each mixed tie and both equal-sign pairs are present. The check
compares both streams and feeds the observed values into the replay.
It records the separate rustc -O probe for comparison. The consumer
profile is authoritative when the standalone optimizer differs.

The committed stream stores the arm64 observations. For a Rust-free
build, only the mixed-zero answers change under the right-operand
rule. The opposite configuration also runs in every full check.
This validates both configurations locally. The new Linux executable
was not run on the Mac.

## 3. NaN propagation and the W9 survivor

The old suite missed a union that retained a NaN first operand. I ran
the changed equality guard against test_ps_audit_w9 before the fix
and observed a failure on all three arms. The new harvest includes
both the printed approximation of row 352 and the binary32 30-degree
rotation about (1,1,1). The latter returns the bounds from the report.
Each position of both poses, the local bounds and both union boxes
receives negative zero, both infinities, a NaN and both signs of a
subnormal. The comparison preserves every input bit. Only result NaNs
compare by class. All other result words compare exactly.

The exact W9 equality edit runs on the minNum configuration. With
right ties, an equal-branch mutation alone can still select the
correct number, so both host extrema also have independent NaN
propagation faults. Test failures must come from complete K test
reports. A compiler rejection or an invalidated test cannot satisfy
the named mutation check. The P2 subtraction is equivalent because
the masked operand is zero or one. It is recorded in
mutation-survivors.tsv. The rotated corner vectors that reject W6
and W7 remain present.

## Remaining source ownership

Commit 8b4ca6922f moves the candidate mover list into K. The live
broadphase emits entity and mover words. K orders them, finds the
source span, chooses swept or active movers, writes the candidate IDs
and requests any further spatial query. The linked comparison varies
source, motion and available space and injects a skipped entry. The
driver still visits live geometry. This change earns no additional
complete row.

## Checks and measurements

The two target configurations each passed 177 tests under optimized
native, ASan/UBSan, Pilot and Node wasm. The alternate configuration
was tested on arm64 with the right-operand bit set. Its joined hash is
the opposite_sha256 in evidence.json. Both the rounded and full-precision
versions of row 352 failed the exact W9 edit in a separate focused test.
The Rust tree was unset in the standalone K check. There are 1,548
portable rows and 16 target observations. Of the portable rows, 66
have NaN inputs, 64 have positive infinity and 64 have negative infinity.
The smaller stream includes four NaN rows and two with both infinities.
The final Lean count is 493/1,005, leaving 512 runtime checks.

The window sweep rejected 39 of 40 edits. Skipping the Fixed shortcut
still places the identity box once. The mover sweep rejected 28 of 29.
Changing the initial offset has no effect because each read is preceded
by assignment from the lower bound. Both equivalences are in
mutation-survivors.tsv. The fast stage rejected 65 edits in total.
Only the remaining four needed a full replay. No fault timed out.
See oracle/km/audit8 for the raw runs and the checked input hashes.
The prior samples retain their original compiler pins and are excluded
from these totals.

## Linked calls and integration

Commit 3f96c9a24f inventories the generated callers. The first pass
identified 42 calls without individual checks across the partial files.
Thirty affected regular terrain results. Eleven needed direct state
and value assertions. The last needed a stale explicit root to expose
the change in the refusal returned by the public binding operation.

Of 89 distinct names, 68 have terrain or ordinary-hook witnesses,
three have binding or scratch comparisons and two support four window
operations. The remaining 16 have direct ABI witnesses only. All 17
names in the five complete rows are in the first three groups. See
adapter_entries and adapter_bypasses in evidence.json for the split.
The linked driver matched 6,144 travel cases, 1,100 mover comparisons
and one million ordered indexes. It accepted 313,523 and refused
686,477 of those indexes. The Data decoder remains in Rust.

The default command now checks differential agreement, following the
coordinator's guidance for a failing stock suite. It preserves each
Cargo status and compares case names, outcomes and assertion operands.
It rejects a build failure or a change to either failure set. Strict
mode also requires green dependent suites. Both source tests passed,
as did 62 ordinary terrain cases and two separately enabled wide cases.
The two consumer runs agreed on 764 passes, 284 ignored cases and
three failures. Cargo returned 101 for both. The failing 2D earlier_rows
case reported reserved_body_flags. The first differences in the two
3D save comparisons were at bytes 1,788 and 882. The ledger gives
no rung 3 credit.

The complete check exited 0 from a clean export of 3f96c9a24f on
compiler 3214567e. All 91 named edits were refused by test failures.
The exact W9 challenge ran separately. The joined program and both
vector hashes match the Rust-free run. The optimized standalone
probe agreed with both consumer tiers on all four zero pairs here.
The stricter rung3_passed result is false.

## Historical response on 91ed8193

The rest of this file records the earlier audit. Its measurements,
zero handling and shell exit rules describe that earlier revision.

### Rotated bounds and corner guards

Both reviews found that dropping corner 7 could leave the entire check
green. The later review also demonstrated this in the placement loop.
The Rust reference in `oracle/harvest.rs` now exercises two asymmetric
boxes in all eight reflected orientations, four rotations, Advance and
Jump without a prior pose, and both the visitor and endpoint. This adds
256 answers. The additional mixed-zero union brings the portable set
from 905 to 1,162. The Rust functions compute every expected answer.

The three named edits in `oracle/mutations.json` change 8 to 7 independently
in the error allowance, placement and advance radius loops. Each fails a
window replay batch. This includes the reported placement with minimum
y of approximately −64.363373 and the two advances of the 10 × 20 × 30
box. `test_ps_corner_index` also checks the corner numbering directly.

### Signed zero and raw ABI boundaries

The regression commit 38f13ed42 failed seven checks before the fixes.
The failures covered the mixed union, support minimum, invalid input tag,
scratch underflow, both reference-count limits and a row-count overflow.
The implementation change is d4c8e7bf2.

* For opposite zeros, K chooses −0 for minima and +0 for maxima.
  `oracle/zero.bin` holds four arm64 Rust observations including both
  orders. The zero replay runs under the three K test arms and Node.
  `test_ps_sign_tie` checks both f64 orders. The portable harvest
  includes the exact mixed union from the later review. Rust permits
  either sign on these ties. The earlier x86 observations therefore
  need not be bit-identical to the arm64 ones. NaNs compare by class.
* `ps_refs`, `ps_rows` and `ps_release` saturate outside the representable
  range, including a release whose byte product would overflow. These
  are defensive choices for raw calls that cannot be constructed from
  valid Rust state. The checked scratch API still returns its specific
  overflow and capacity errors. `ps_settle`, `ps_open` and `ps_kind`
  reject input tags above 3. The counts, tags and their legal neighbors
  are exercised in `oracle/extra/audit.lsrk`.

### Scaling and the remaining Rust work

`index.lsrk` sorts a permutation by heap order with a source-index tie
break. `ps_order`, `ps_pair_swaps` and `ps_unique` now take O(n log n)
work even for reverse input. Pair payloads move according to the
permutation. Region slots, root IDs, owner keys and pair words are
prepared once. `ps_first` uses lower bound. For opaque records the driver
lends one requested midpoint to `ps_seek` at a time.

`ps_intern` uses a growing open-addressed directory and advances through
sorted occupied IDs. `ps_valid` orders IDs and keys, then joins contact
references by binary search and checks counts. Tests cover rehashing,
a gap at the last live number, exact workspace size, insufficient space,
malformed rows, second-word lookup and one-word pair misses.
`oracle/scaling.rs` checks the resulting arrays, every assigned ID, valid
contacts and a missing key at 200, 1,000, 4,000 and 16,000 rows. The
evidence records elapsed nanoseconds under `ordered_index.scaling_ns`.
The timings cover individual native calls and the bridge. Collisions and
out-of-order inserts into the typed reverse list can still be expensive.

After these fixes, `prepare.lsrk` also took over entity-slot limits,
implicit collider charges, distinct missing roots, and body-before-collider
error precedence. The capacity tests include equal limits, one above,
equal indices with different generations and an empty list. The
candidates row stays partial. The seven partial rows in `coverage.csv`
identify the Rust callbacks, typed proxies, PagedMaps and Data codecs
still in use. No row claims a K byte decoder.

### Skipping a linked call

The terrain binaries and the ordinary-ground driver exercise 31
individual skips. Separate probes compare all four window operations
and the real public binding and scratch calls. In `oracle/binding_probe.rs`
the valid binding succeeds on both trees. Returning success in place of
`ps_check_binding` changes all seven error answers, including material,
liveness, sensor, domain and planar refusals. Skipping `ps_scratch`
changes the charge at the limit, the next byte and the overflow result.
The harness checks the unmodified Rust answer before each fault and
requires exactly the affected observations to differ.

### Reproduction and mutation accounting

The launcher accepts `--evidence FILE` and resolves a relative FILE
from the caller. The default is under the supplied Cargo target directory.
The Rust-free check was run from a Git export with `RUST_TREE` unset.
It matched all twelve shared K files and the base snapshot 006 license.
The complete check uses only the supplied tools, trees and scratch area.
The command and host details are in `evidence.json`.

Raw samples in `oracle/km/refresh` cover all twelve K files. The types
file offered no sites. Of 440 seeded faults, 421 were refused immediately
and none timed out. Nine survivors became named regressions covering
three corner bits, a partial pair match, four slot cases and continuing
after refusal. The ten result-preserving changes have individual entries
in `mutation-survivors.tsv`. Rebuilding an unchanged hash directory
preserves its contents but costs additional time. The original sampling
records are retained, including all 19 initial survivors.

### Result of the complete check

On compiler 91ed8193 and rustc 1.100.1, all 158 tests passed in native,
sanitizer, Pilot and wasm. All 72 named faults failed a specific test.
The three corner edits first failed batches 256, 320 and 256 respectively.
All 33 linked skip checks and the window bypass probe detected the
injected change. The million generated stores produced 313,523 accepts
and 686,477 refusals with no disagreement.

The two source-package tests and two additional wide draws passed.
Each full consumer run recorded 764 passes, 284 ignored cases and three
failures. All 1,051 outcomes and all failed assertion operands matched.
The stock failure in earlier_rows concerns reserved body flags. The first
byte differences in durable_save and observe were 1,788 and 882. Both
Cargo runs exited 101. The outer command exited 1, so rung 3 stays open.
See `research.md` for the per-tier breakdown and `evidence.json` for
the recorded commands, digests, failures, skips and timings.
