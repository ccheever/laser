# Response to the independent audits of the `walk` group

## Round 3: AUDIT.md (revision 549c1a092f, compiler 335a4d45)

The verdict was VERIFIED WITH GAPS, and both rows were confirmed
`complete` at rung 3. Both rows remain so. The numbers in this section
come from `./check.sh` run from a `git archive` of b9f5aca507 (the
branch after merging `origin/port/exact3` at e8e8008207). It used
compiler 3214567e, the pin `$K_PIN` names now, and rustc 1.100.1 (see
[evidence.json](evidence.json)).

### F1: `cs_spans_commit` accepted surplus replies, unguarded

**Held.** The guard at `spans.lsrk:172` was right: it requires exactly
five reply words per request. No test sent more replies than requests,
though, so X11 (`replies.len/5!=requests.len` changed to `<`) passed
everything. `kmutate` proposes `==`, `true`, `false` and `and` at this
line, but not `<` or `>`. That is why the sweeps never tried it.

**Changed.** spans.lsrk is unchanged. `test_cs_walk_reply_count` in
`oracle/span_tests.lsrk` makes the audit's reproduction a test:
- One request with 10 reply words is refused, and no cell changes.
- 6 words and 4 words are refused.
- Two requests with 5 words are refused.
- One request with exactly 5 words commits and writes cells 0 to 4 as
  1 to 5.

The named fault `reply_surplus` applies X11 on every check.

**Covered by:**
- The three-arm run: 39/39 tests.
- The named faults, which the check requires to fail: 39/39 rejected.
- By hand under 3214567e: the fast replay fails (rc=1) for X11 and for
  the `>` variant, against a passing control (rc=0).

### F2: `eq_at` with a parameter needle

**No defect, no change.** Each check run still compares 1,000,000
generated binding queries with stock Rust.

### The joined Lean count

The audit counted 2,665 joined sites against the 2,666 committed; the
difference comes from other groups' merged sources. Under 3214567e:
- The joined module has 2,665 sites, 1,553 approved and 1,112 residual.
- The standalone module stays at 186 of 493.

### Vendored base (R13)

This directory vendors no base file, and `$KPORT/STALE-BASE.tsv` has
no row for `contract/syntax/walk`. Its `contract/syntax` row names the
crate lead's `vendor/base`, which is not this group's to edit. All four
files there are byte-identical to snapshot 007, the newest; `SNAPSHOT`
still reads 006. The walk K calls no base function.

### The repository gate

The audit noted that `check.sh` does not run `npm run check`. That is
the repository-wide gate, not part of this group's check. It was run
once on the merged branch and passed (22/22 cap tests, issue format,
337 LLP documents with 0 reference errors).

### Rerun on compiler 3214567e

| Check | Result |
|---|---|
| Lean | Standalone 186/493 sites. Joined 1,553/2,665 sites. Both modules built for native64 and wasm32, also with no Rust tree present (`./check.sh build`). |
| Three-arm tests | 39/39 |
| Named faults | 39/39 rejected |
| Node WebAssembly | 309 walk queries and 158 span locations matched |
| Native corpus | 159,284 boundary calls, 13,142 distinct inputs. 13,086 trees and 315,517 span visits matched. |
| Generated binding queries | 1,000,000 matched |
| Rung 3 | 167 contract-syntax tests and 1 contract-validate test passed with both files replaced. The 2 in-crate audit tests passed on stock Rust and on the adapter. |
| Panics | Front and back matched |
| Harvested replay | 13,086 files, 60,476 map entries; digest 49af920a5d74f029 on both sides |
| Bypasses | 13/13 rejected |

Every other evidence field equals the 335a4d45 run, except the
compiler hashes and the joined module's sha256.

### Mutation sweeps

As STEER allows, the 335a4d45 results are kept for the two files whose
text, vectors and tests did not change:
- binds.lsrk: 69 of 69 refused.
- walk.lsrk: 715 of 723 refused.

spans.lsrk was swept again under 3214567e because its tests changed. It
refused 535 of 544, and the 9 survivors are the same 9 already
explained in [mutation-survivors.tsv](mutation-survivors.tsv).
`oracle/mutations.tsv` holds the new spans rows; only the seconds
column differs from the earlier ones.

### Time under 3214567e

`./check.sh bench`, per traversal, median over nine pairs:
- Prepacked K: 530 ns slower than Rust (498 to 1,239).
- Projected K: 4,123 ns slower (3,570 to 7,457).
- The Rust-against-Rust control: -2 ns (-156 to 9).

`oracle/scale.sh` at 15,000 reversed keys, best of five per round over
three rounds:

| Rebuild | K adapter | Rust |
|---|---|---|
| BTreeMap | 7.9 to 13.3 ms | 0.22 to 0.23 ms |
| `extents` | 8.5 to 18.4 ms | 0.91 to 1.03 ms |

The host's load average was 195 to 205 throughout.

## Round 2: AUDIT-2.md (revision aa1a78cb3, compiler 2f0700f0)

That audit refuted both rows. Each finding was checked again against
the tree after 94a72d93e. The subsections below record what still
held, what changed, and which check covered it. Their numbers come
from `./check.sh` run under compiler 335a4d45, before round 3; the
round-3 section above gives the current ones.

### Finding 1: stack overflow on 150,000-deep `Expr::walk` and `Node::walk`

**Still held.** The adapter's deep projection (`Shared::nodes` and
`Shared::rootexpr` in deep mode, generated by `oracle/adapter/project.py`)
recursed on the Rust stack before K was called.

**Changed.** Deep projection is now generated as reserve-then-fill:
`Doc::reserve` hands out a row ID for each child `Node` or `Expr` and
puts the child on a work list. `drain` fills reserved rows in place
(`Doc::put`) until the list is empty. The Rust stack no longer grows
with depth. `Node::walk` and `Expr::walk` enter through `deep_nodes` and
`deep_expr`. The native corpus (`oracle/corpus.rs`) used to run on a
128 MiB thread. It now runs on the default main-thread stack.

**Covered by** `oracle/probe.rs` `deep()`. It builds and takes apart a
150,000-deep `Expr::Some` chain and a 150,000-deep `Node::Element` chain
in loops, and prints `Expr::walk`, `Expr::operands` and `Node::walk`
counts (150001, 1, 150001). `bypass.py compare` requires the K-backed
probe's output to equal the stock driver's byte for byte, on the default
8 MiB main thread. The frozen vectors were regenerated with the new
projection: the 13 trees and every answer are the same size, and only
row IDs move. One unused row and list now come first, so no projected
root has ID 0.

### Finding 2: quadratic map rebuilds in `cs_walk_rekey` and `cs_walk_map_step`

**Still held.** Both functions used insertion into a sorted prefix.

**Changed.** Both now do what Rust's `BTreeMap: FromIterator` does: a
stable sort by key, then keep the last of each run of equal keys.
- `cs_walk_rekey` runs bottom-up merge passes (`cs_walk_merge_pass`,
  `cs_walk_sort`) between the edge range and caller-lent scratch, then
  makes one in-place pass to remove equal keys. `cs_spans_commit` takes
  `edit scratch`. It refuses a scratch shorter than the longest logged
  map before writing anything.
- `cs_walk_map_step` is a resumable bottom-up merge sort over pair
  indices. Its new cursor (`phase, width, start, i, j, k, flip, live`)
  asks the host for one `Ord` comparison at a time, at most n log2 n of
  them, then n-1 neighbour comparisons to keep the last equal key. It
  takes `edit scratch` and refuses a short one with status and value
  `CS_NONE`.

**Covered by:**
- `test_cs_walk_opaque_scale`: 64 reversed keys, and 64 keys over 13
  values. It asserts the comparison count is at most 64*6+63 (insertion
  sort needs about 2,016), and checks the result against a direct
  reference. Odd lengths 3 and 5 end in each buffer.
- `test_cs_walk_rekey_scale`: 40 pairs over 11 key values, plus one
  rewritten span. It checks the result against a reference, refuses 39
  scratch words and accepts 40.
- Named faults `map`, `map_stable`, `map_copy`, `map_scratch`,
  `opaque_map`, `opaque_last` and `opaque_scratch`.
- The probe's 15,000 reversed keys in a `BTreeMap<Span, u32>` and in
  `NameSpans.extents`, compared with stock Rust.
- `oracle/scale.sh`, which times both rebuilds as release builds (stock
  crate and K adapter, separate target directories). On this shared
  host (load average about 195), the best of 5 in each round over 3
  rounds:

  | keys | stock map ms | K map ms | stock extents ms | K extents ms |
  |---:|---:|---:|---:|---:|
  | 1,000 | 0.013 to 0.017 | 0.41 to 0.49 | 0.022 to 0.026 | 0.50 to 0.54 |
  | 5,000 | 0.063 to 0.082 | 2.2 to 2.6 | 0.27 to 0.34 | 5.1 to 9.2 |
  | 15,000 | 0.19 to 0.25 | 12.7 to 23.5 | 1.1 to 1.2 | 19.4 to 30.8 |

  The audit measured 873 ms (map) and 1,203 ms (extents) at 15,000 keys.
  K is still 40 to 100 times slower than Rust, which keeps the map in
  place. Each K comparison crosses the FFI, and the adapter marshals
  the map into rows. Growth from 1,000 to 15,000 keys is about 30 to 50
  times, not the 225 a quadratic sort would give.

### Finding 3: mutants M1a (`ty==174`) and M1b (`ty==186`) survive, and BTreeMap masks K

**Partly fixed already.** `test_cs_walk_map_kinds` (commit 94a72d93e,
after the audited revision) rekeys a 173, a 174 and a 186 map. Both
mutants now fail the fast K replay with rc=1 (checked by hand against
a passing control). They are also named faults `margin_map` and
`write_map`, which the check requires to fail.

**Still held: the masking.** The generated `Wire::apply` for every
`BTreeMap` field, and the generic `BTreeMap` path, rebuilt the map with
Rust `insert`/`collect`. Rust re-sorted and de-duplicated whatever K
published.

**Changed.** Rust no longer sorts K's output. Each rebuild appends K's
entries in K's order and asserts that each key is greater than the
previous one ("K published an unsorted map"). `ExpressionRanges`
asserts that each source ID is new ("K published a repeated source
ID"). A K that skips a rekey now panics in the adapter.

**Covered by** the probe's `names()`. It fills every public `NameSpans`
map (extents, names, sources, margin_values) with keys that the visitor
reverses and folds together. The new harvested replay goes further:
every one of the 13,086 parsed files from the suite capture is visited
whole (`File::visit_spans`) with a visitor that moves and merges keys,
once through stock Rust and once through the K adapter. `bypass.py`
requires identical output. Across the replay, 60,476 public map entries
and 29 margin values were rebuilt, and 11 files carried collection
writes. The stock and K digests both equal 49af920a5d74f029.

### Finding 4: no `impl VisitSpans for ExpressionRanges` in the adapter

**Still held.**

**Changed.** The adapter implements it through `run`, as every other
located type does.

**Covered by** `oracle/adapter/audit_tests.rs`, two in-crate tests
(`ExpressionRanges` is `pub(crate)`). They move source IDs through a
direct `ExpressionRanges::visit_spans`, the empty-source reservation
included. `run.sh` appends them first to the stock `spans.rs` and runs
them, then to the adapter. The evidence requires both runs to pass the
same two tests (`adapter_in_crate_tests`).

Doing this exposed a harness defect. Cargo reused a test binary built
from another scratch copy, the instrumented harvest tree, because the
fingerprint matched and the dep-info named unchanged files there. The
first stock run reported 0 of the 2 tests. The stock run now passes
per-run rustflags (`-L dependency=$here`), as the integrated run already
did, and the check requires `Compiling contract-syntax` in its log.

### Finding 5: committed evidence.json was stale

**Already fixed** at b63653593 (compiler 9d7587d8). It is made again
here under 335a4d45: Lean 186/493 standalone and 1,551/2,666 joined,
38/38 three-arm tests, 38/38 named faults, 13/13 bypasses, 2 matched
panics, and 167 syntax tests plus 1 validate test. The compiler pin and
rustc are read from the run.

### Finding 6: `eq_at` with a parameter needle; `cs_binds_at` with single and names

**No defect.** Compiler Update 2 made `eq_at` compare any needle.
`cs_binds_contains` checks the length before `eq_at`, as that update
asks. The audit's own 1.2 million generated queries matched. The probe
compares 1,000,000 generated binding queries on every run.

`cs_binds_at` with both `single` and `names` set cannot come from Rust:
a singleton is `slice::from_ref`, so `Binds` holds one names slice.
NOTES.md now states the precondition for direct K callers: pass one or
the other.

### Audit mutations and new sweeps

The audit's M2 to M9 were already refused. The full `kmutate` sweeps
under 335a4d45 seeded every proposed fault in each file and ran it
against the committed vectors and tests. binds.lsrk refused 69 of 69,
walk.lsrk 715 of 723 and spans.lsrk 535 of 544. The sweeps first turned
up three walk.lsrk faults (lines 51, 179 and 251) that the renumbered
vectors no longer caught, and two spans.lsrk refusal guards that needed
a nonzero list ID and an offset range. Each now has a direct test:
`test_cs_walk_arm_pattern_kind`, `test_cs_walk_match_operands`,
`test_cs_walk_node_root_range`, `test_cs_walk_rekey_offset` and
`test_cs_walk_rekey_single`. Every survivor is in
[mutation-survivors.tsv](mutation-survivors.tsv) with the reason the
changed program is the same program.

### Coverage

Both rows stay `complete` at rung 3. The coverage notes name what Rust
does: it runs the caller's visitor closure and the `Ord` of opaque map
keys when K asks for one comparison, verifies K's map order, and
marshals rows and references. K selects, orders, sorts, removes equal
keys and publishes.
