# Response to both independent reviews

## Rotated bounds and corner guards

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

## Signed zero and raw ABI boundaries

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

## Scaling and the remaining Rust work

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

## Skipping a linked call

The terrain binaries and the ordinary-ground driver exercise 31
individual skips. Separate probes compare all four window operations
and the real public binding and scratch calls. In `oracle/binding_probe.rs`
the valid binding succeeds on both trees. Returning success in place of
`ps_check_binding` changes all seven error answers, including material,
liveness, sensor, domain and planar refusals. Skipping `ps_scratch`
changes the charge at the limit, the next byte and the overflow result.
The harness checks the unmodified Rust answer before each fault and
requires exactly the affected observations to differ.

## Reproduction and mutation accounting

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

## Result of the complete check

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
