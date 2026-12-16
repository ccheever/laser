# Pages on compiler Update 7

All assigned tests passed. The linked suites and stock Rust have
identical outcomes, including two failures outside this group.
The differential check passes. Full integration remains red and
no coverage row was raised. See AUDIT-RESPONSE.md for G1–G5.

I merged port/exact3 at aa4e82d684. The check used Laser 3214567e,
Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64. The clean group
archive started at 8e76fea224. Before instrumentation I refreshed
the scratch binding generator to 64f8f07118 to avoid challenging
destructors during panic cleanup. The 79-test run used that adapter.
The final archive at fbceb458cc adds the pool header regression.
I rebuilt both targets without the Rust tree, reran all 80 K tests
and regenerated evidence.json using those results. The production
source, vectors, compiler hash, Wasm bytes and adapter files matched
between runs. The additional test changed only the test inventory,
test source hash and audit name count.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 13 | 3,101 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The stream is complete at 59 lines. The map and index are partial at
1,033 lines. Ten test files accounting for 2,009 lines were replayed.
The parent and sibling ledgers have no duplicate Pages paths.

## What moved into K

* paged.rs now publishes poison in the same K call that selects
  each user operation. The initializer, predicate and mutation
  windows are covered by the new state test and the original
  unwind tests. Rust retains the actual callback bodies, backing
  memory and typed references.
* paged_index.rs and the block tree now use a K clone operation
  for private descriptors. A live descriptor offset is unique
  until Drop. The private counter can roll over. A failed clone
  restores it. Public raw handles still refuse exhaustion. K caps
  growth at the u32 loan limit and accepts the final whole page.
* The complete stream and ten replayed test files retain their
  earlier status. No generic key or payload copy was converted
  to an unchecked byte representation.

## Checks

Run ./check.sh from examples/exact3/game/core/pages using the tool
and tree variables from README.md. The recorded results include
the shared prelude, complete test entry statuses, executable and
source hashes and all four stock and linked profiles.

* Native64 and Wasm32 each approved 702 sites and retained 821.
  The imported cell graph approved six of six in each build. The
  Store replay approved 221 and retained 93. The archives have
  126 and 36 disjoint global definitions. The shared prelude now
  comes from base/join for all five stages identified by G5.
* All 54 public stock tests, 56 assigned development tests and
  24 enabled release tests passed. The paging filter includes one
  extra test. It reported 63 distinct successful K returns.
* Both original stream challenges failed the intended test after
  a successful K call. All 31 release entries matched stock without
  perturbation. With one reply changed per entry, 18 gave different
  answers and 13 panicked. All 31 separately compiled controls that
  discarded K replies were rejected. The check also caught 31 stock
  trace substitutions, a full substitution and 117 omissions.
  In a separate reproduction of the audit's ignored-call fault,
  all 57 filtered cases passed but the new probe rejected the
  Rust stream bodies. Both challenged tests also caught the bypass
  by continuing to pass when their K commands changed.
* Optimized native, ASan/UBSan and Pilot agreed on 80 Pages and ten
  Store tests. Native matched 34,815 numeric operations and 36,876
  typed row edits. Wasm matched 672 directory edits, 18,438 typed
  edits and 146 cell changes and refusals. The replay covered eight
  histories and 685 ordered comparisons. The f32 transport case used
  130 signed keys, both zeros, infinities, NaN and subnormals.
* The stock comparison matched 3,072 hinted batches, 39,936 edits
  and 396,288 probes. All 7,200,000 decoder inputs matched across six
  layouts including 5,180,630 refusals, offsets and public texts.
* The focused checks refused 73 Pages and two Store mutations. The
  refreshed samples refused 38 of 40 pool and 40 of 40 turns edits.
  The two survivors are capacity equalities. Including the historical
  samples at their own pins, the total is 679 of 694 production edits
  refused, 15 explained equivalents and 40 of 40 Store edits refused.
  See mutation-sample.tsv, mutation-survivors.tsv and mutation-inputs.tsv.
* The parent ledger and seams checks passed. The parent provider
  check confirmed the shared base files match snapshot 007. Pages
  holds no private base files. The parent build stopped at the
  following difference, which belongs to the lead.

```
game/core/shared/records.lsrk differs from its provider
```

The independent compiler step, bash oracle/build.sh from core with
the normal tool environment and scratch output, passed for all
274 joined sources. Both targets approved 8,806 of 16,014 sites,
with 7,208 retained. Wasm exported all 901 public functions. The
parent's normal build still fails the provider check. Two earlier
attempts from a core-only archive lacked the sibling snapshots and
Game Data sources. The provider result above is from the full tree.

After two timeouts at 60 seconds, npm run check passed in 30.52
seconds. Each component also passed separately, covering seven
budgets, 22 regression tests, issue format and 2,371 references
across 337 LLP documents.

## Measurements

The medians for seven 65,536-key first passes were 3.58 ms in
Rust and 78.09 ms in K. Peak RSS medians were 3,872 and 4,704 KiB.
Load on this machine exceeded 400. Treat the times as diagnostics.
See bench.csv for all paired samples.

The retained benchmark keeps 200 snapshots per trial. At 64,000
entries, the K-linked map allocated 26,794 bytes per edit versus
6,671 in stock Rust. The linked set allocated 2,432 versus 1,941.
Map times were 2,401 and 1,239 ns per edit. Set times were 752 and
281 ns. See the update7 rows in retained.csv. The review's full
memory debt table is in AUDIT-RESPONSE.md. Keep the shipping Rust
path.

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

The unassigned release audit also fails on unmodified Rust. Running
bash oracle/reference.sh exited 101 with one pass and one failure.
game/store/src/column/codec.rs returns zero copy counters in release.

```
test cow_paging_020::column_copy_stats_and_audit ... FAILED
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

## Remaining scope

K cannot lend a field of an arbitrary caller-defined Copy type.
The affected declarations span up to 40 of 555 map lines and
114 of 478 index lines, including already ported work. Both probes
still exit 2. See the lane BLOCKERS.md, repro/entry.lsrk and
repro/borrow.lsrk. Rust owns the Rc backing chunks and executes
game-defined Ord, Data, resource hooks, closures, panic delivery
and unsupported diagnostics. The raw word count and serial are
bounded by u32. Tests exercise the limit arithmetically. Linux,
a full-size loan and billions of live operations were not run.
