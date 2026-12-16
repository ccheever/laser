# Pages after the December 16 shared interfaces

The Pages differential check passed. Both partial files now call
the published K operations. Neither row
was raised. The public API still needs typed payload loans and game
callbacks. Keep the shipping Rust path. The independent audit history
is in AUDIT-RESPONSE.md.

The group merged port/exact3 at 2eb275736a and again at
6af607bf61. No Core source or lead instruction changed in the second merge.
The run used compiler
3214567e, Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64. The
implementation commits are f3d2f35a46 for paged.rs and b2648cd6d4 for
paged_index.rs. Commit 86def12204 added the shared trace and retained
reference clients. The initial standalone block client still used an
obsolete get_mut loan and omitted its generated arena bindings. After
fixing both I reran the check. I ran the additional shared vector step
in that same results directory and repeated it from a clean archive.
Generated native and Wasm inputs, Wasm bytes and arena bindings matched
that archive with the Rust tree unset.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 13 | 3,101 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

One source file is complete at 59 lines. Two are partial at 1,033
lines. Ten test files accounting for 2,009 lines are replayed.

## Changes and limits

* **paged.rs, 555 lines.** Shared blockbind owns typed rows,
  copy on write and swap removal. K hands back the moved row for
  directory redirection. Shared pagehash binds four callbacks and
  owns the memo on each ordinary slot. The adapter still materializes
  references, holds custom values, calls game Data, supplies a
  contiguous vector and decodes the signed map into a temporary K
  root. Bindings to the pinned private producers use their qualified
  Rust names. Other games need their own registration and operations.
  An exact combined Work reply and a live typed digest are outstanding.
* **paged_index.rs, 478 lines.** Shared tickets owns paired roots,
  ticket payloads and vacant links. Shared ordkeys selects operands
  and interprets numeric and registered Labelled comparisons. The
  adapter keeps open key handles, arbitrary game Ord and stable Rust
  references. It grows both pools on a shortage because a single
  retry code covers both. NOTES.md lists the missing interfaces.
* **Limits.** Raw directories use u32 words and serials. Private
  owners roll over only with unique live descriptors. The arena
  extent is limited to 2,147,483,647 rows. Arithmetic probes test
  the boundaries. Full-size loans, billions of live operations and
  Linux were not exercised.

## Checks

* Native64 and Wasm32 each approved 802 of 1,688 Lean sites. The
  cell graph passed six of six on each target. The Store projection
  approved 221 and retained 93. Native archives had 162 and 36
  disjoint global definitions.
* Optimized native, ASan/UBSan and Pilot passed 83 Pages, ten shared
  and ten Store tests. Wasm also passed all ten shared tests. Native
  and Wasm each matched 120 bound-row, 59 page-hash, 1,422 ticket and
  715 order observations from the lead's Rust vectors. Each of the
  four native clients rejected both a skipped call and a replaced reply.
* The stock replay passed 54 public cases. The linked runs passed all
  56 assigned development cases and 24 enabled release cases. The
  paging filter includes one extra case. It observed 73 distinct K
  returns. All ten original-test challenges failed the intended
  test after a successful K call. These include the two streams,
  three bound-row operations, resource hashing, ticket read and
  commit, comparison resume and Labelled ordering.
* Numeric comparisons matched 34,815 operations, 3,072 hinted
  batches, 39,936 edits and 396,288 probes. Native matched 36,876
  typed edits. Wasm matched 672 directory edits, 18,438 typed edits
  and 146 cell changes and refusals. All 7,200,000 decoder inputs
  matched across six layouts, including 5,180,630 refusals and
  the associated offsets and public text.
* All 76 focused Pages mutations failed their intended tests in
  completed three-arm runs. Both Store mutations were also refused.
  Replaying the evidence writer produced a byte-identical receipt.
* The only edited implementation file in the sweep was the new
  loanwork.lsrk. It refused 39 of 40 sampled changes. At four words
  both versions of the surviving guard return zero complete pages.
  The historical samples at their recorded pins bring the total to
  718 of 734 Pages changes refused and 16 equivalents documented.
  Store remains 40 of 40. See mutation-sample.tsv and mutation-survivors.tsv.
* The parent ledger and providers passed. The parent's normal build
  then stopped at the following lead-owned receipt.

```
Stale sweep for actions: ['compiler-pair']
```

The independent native and Wasm builds of that same 384-source
join each approved 11,641 of 20,857 sites. Wasm exported all 1,008
public functions. The repository's npm run check passed in 48.72
seconds before the second merge. A repeat hit the 60-second limit
with `LLP references and metadata: spawnSync python3 ETIMEDOUT`.
The unchanged retry passed in 54.51 seconds, including 22 regressions
and 2,549 references in 337 LLP documents.

## Causal checks and retained references

All 31 release operations matched stock. When a successful reply was
changed, 18 operations returned different answers and 13 panicked.
All 31 separately compiled controls that called K and discarded the
reply were rejected. The gate also rejected a complete stock trace,
31 individual stock substitutions and 135 individual return omissions.

The borrowed-reference client held keys and values across a sibling's
growth, 513 removals and subsequent slot reuse. Stock and linked
versions agreed on encoded bytes' checksums, cached and fresh digests,
key contents and the original NaN payload. See oracle/borrowed.rs.

## Retained edit costs

Median of three release trials with 200 retained snapshots, starting
at 64,000 entries. See the shared-stock and shared-linked samples in
retained.csv. The separate first-pass timings in bench.csv are from
the previous audit.

| Collection | Build | Bytes allocated per edit | ns per edit |
|---|---|---:|---:|
| Map | Stock | 6,671 | 745 |
| Map | Linked | 131,102 | 8,527 |
| Set | Stock | 1,941 | 254 |
| Set | Linked | 0 | 753 |

The map's allocation debt grew from 26,794 bytes per edit on the
previous linked build. Bound storage reserves an extent for every
physical page, including branches and spare capacity. Both ticket
pools grow on the same retry. The allocation counter measures new
allocator requests during the edit window, excluding the initial
build. The set had room for all 200 edits at this size. It allocated
65,986 bytes per edit at 16,000 entries. Zero allocations in one
window does not imply that a set needs no memory.

## Integration

Stock and linked results below are identical.

| Package | Profile | Passed | Failed | Ignored |
|---|---|---:|---:|---:|
| exact-game-core | development | 886 | 1 | 19 |
| exact-game-core | release | 473 | 1 | 16 |
| exact-game-physics-kinematic | development | 116 | 0 | 0 |
| exact-game-physics-kinematic | release | 59 | 0 | 0 |

The original registration test requires the pinned Bun. Installation
is outside the lane.

```
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
```

The unassigned release audit also fails on unmodified Rust. The isolated
bash oracle/reference.sh run exited 101 with one pass and one failure.
game/store/src/column/codec.rs returns zero copy counters in release.

```
test cow_paging_020::column_copy_stats_and_audit ... FAILED
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```
