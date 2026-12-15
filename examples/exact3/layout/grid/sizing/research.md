# Axis sizing study

Measure the fractional-track fixtures through optimized LayoutJob calls on
the same input sequence. Alternate stock and K runs, check width vectors,
report elapsed nanoseconds and peak RSS per process. Treat these pairs as
a baseline only. Include job and adapter costs. No replacement claim.

## Fraction search

Eight harvested width sequences passed native, forced ASan/UBSan and Pilot
after a failed run exposed a missing u64 conversion. The current join uses the
tracks group's math.lsrk and stages.lsrk. The shared conversion rounds
two-limb integers directly to binary32. Candidate indices are axis-local. Overlapping intrinsic searches
must reset every visited flex flag. This slice covers definite inputs only.

## Finalization

The same eight inputs now check the synchronous finalizer as well as the
incremental search. LayoutUnit addition and narrowing come from the
vendored layout unit. The synchronous path skips intrinsic flex expansion
when there is no definite basis. Allocation failure returns an out-of-unit
sentinel and the caller discards the draft. Subsequent traces add
overflow, gap and alignment comparisons.

## Resumable owner

The prefix array also indexes span groups, with key zero for the flexible
group. Item links keep collection order and allow the four-entry backward
search. The allocator releases all arenas on owner destruction. Local K
spread helpers keep the planned maximum in a per-track slot and pop the
dirty list in reverse order. Definite and intrinsic flexible searches
reuse candidate storage with a fresh count. The vendored layout API and
unit snapshot are supplied by the grid lead. No base helper was needed.

Initial three-arm runs matched 56 axes including per-step progress and
debug limit work. A separate native overlay passed grid and the default
block suite. An extra ignored block run found a failure on uncached seed
1. The stock run emitted the same two debug trees byte for byte.

## Differential coverage and regressions

The final corpus has eight original width vectors and 64 axis traces.
The axis harness compiles the original private modules alongside a
Rust driver. It records 3,885 calls, including a refusal before collapse.
The steps carry the progress tag, collection order and debug limit visits.
The replay also compares per-track limits, frozen flags, collapsed holes,
all alignment tags, saturated areas, edges and simple finalization. The
frame charges one credit before dispatch. The scheduling tests and the
fixture harness cover that outer loop. The axis trace itself has no
scheduler credit balance to mutate.

The first spread and stretch mutations survived the initial inputs.
A spanning-only group now distinguishes single and multi-track rules in
trace 56. Trace 24 applies stretch to several auto maxima. A private test
initially reported `FAIL test_gd_sz_recent: pilot=Ok(0)` in all three
arms because the synthetic group lacked an active minimum stage. It
now supplies the auto-minimum flag. The other private probes cover a
nonzero refusal slot, a stale frozen flag and exhausted arena pushes.
Probes fill budgeted stores to refusal and also use one-byte loans
for records too large to fit. Production uses growing arenas.
A separate test binary now disables allocation in the generated module
during collection, then restores it. A draft whose baseline push failed
must reject further contributions even after memory becomes available.

## Independent audit preparation

A joint build initially reported LSR0101 on LuWide. The join now reads
types before unit lib and core_power before percentage. The standalone
owner consumes the published track helpers. Sizing retains its own
per-track plan because the track draft interface caps a spread at
4,096 entries. The original sizing code also handles longer axes.

On the first updated build Cargo linked a previous native archive,
reporting `rust-lld: error: undefined symbol: laser_host__ko8_GdSizing_0c85732a183fa353_method10`.
The overlay gets a fresh target per run so generated owner symbols
and bindings come from the same build. All outputs live under the
configured target directory. The clean archive needs no Git metadata
for the port. The check records
the compiler pin from the environment, the binary SHA-256, the reference
revision and the actual rustc version.

A temporary instrumented build found that grid and block together
reached 58 of 60 functions and methods. They missed the owner intrinsic
method and its prefix query. The check now runs the same Rust trace
driver against the adapter and compares all 64 rows byte for byte.
A six-word read supplies the track state that the reference driver
reads directly. A separate generated-session test drives each trace
from the committed input words and checks each result.

A signed slice in an owner once failed with `native K build: unsupported
owner slice or mode`. The new compiler accepts an edited Slice[i64]
and a separate presence bit, making i64::MIN a valid line. K rejects
axes longer than INT32_MAX minus one before construction because the
prefix array has one extra slot. Item counts and indices cross the
bridge at full width and are checked before narrowing. Provider failure
beats a missing input record. Malformed output buffers and counts fail
before the step consumes a provider answer. Tests cover those priorities,
discard of refused drafts and reuse after destruction.

## Portable build

The fixed grid declarations are shared unchanged. A source join remains
necessary for records in call signatures, nested records, edited state
and explicit targets. The native owner is separate from the ordinary
join. The first compiler rejected the arena
build with `unknown type name 'LaserArena'`. The current compiler accepts
the original arena code on wasm32. The gate runs all 64 traces in Node
against both that module and the previous 32-row fixed-array variant,
with a 1 MiB stack. The Wasm driver renews its view after calls that can
grow linear memory. Native session lifecycle is tested separately.

## Wrong results and bypass detection

[The audit response](AUDIT-RESPONSE.md) traces the collapsed-row spacing,
signed-factor and release line overflow failures from the initial
differential run to the new checks. Positive factors alone can expand
tracks. The freeze search must still consider nonzero factors, including
a negative one when there is another positive factor. Reusing the
ordinary collapse rule in synchronous layout discarded real gaps and
shifted every later start. The paths now share positioning with an
explicit flag for simple finalization.

A numerical differential alone also accepted the original Rust answer.
The edge driver now requires the matching generated binding to complete
during each operation, even when the expected answer is a panic.
The control that runs the original Rust finalizer reproduces the exact
answers and misses the required K call. The regular integrated suites
run with the uninstrumented bindings.

## Measurements

[Raw samples](oracle/bench.csv) and [summary](oracle/bench.json) cover
eleven paired rounds of 2,000 complete jobs after warmup. Each round
runs the original fixture assertions. The K sample is between two Rust
runs whose order alternates. Both use optimized standalone drivers,
Cargo release libraries with LTO disabled, and the same job fixtures.
The native K owner is built separately with release optimization and Lean.

| Comparison | p25 | Median | p75 |
|---|---:|---:|---:|
| Integrated time relative to stock | −26.22% | +17.84% | +68.51% |
| Repeated stock time relative to stock | −3.46% | +17.37% | +82.90% |

The shared host was busy and even the Rust control varied widely. GNU
time reported 2,359,296 bytes peak process RSS for each sample. That
resolution cannot separate owner storage from process overhead. An
earlier Python wait4 probe included the launcher's high-water mark, so
the benchmark uses a separate system time child on both platforms. The
comparison includes FFI, copying and one-credit scheduling. It provides
no evidence of speed parity or isolated allocation costs.

## Supplemental failure

The regular grid and dependent block suites exclude no enabled test.
The additional ignored block tests were run on both trees. The output
below is from end_to_end_reuse_and_receipts.rs line 146.

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The first discrepancy in each run is node 5's key, SpaceId(11) versus
SpaceId(0). The complete left and right tree dumps match across builds.
Their joint SHA-256 is recorded under supplemental in evidence.json.
This failure remains unresolved in the pin and is excluded from passing
totals. The million-line clamp and link-map tests remain ignored.

## Independent fault sample

The seed 5 kmutate run tried 40 changes in each of the six production
files. The [initial results](oracle/kmutate.tsv) record one-based
positions. The column distinguishes repeated tokens on the same line.
The driver in [README.md](README.md) runs against fresh copies.

| File | Initially refused | New checks | Equivalent |
|---|---:|---:|---:|
| axis.lsrk | 38 | 1 | 1 |
| flex.lsrk | 39 | 1 | 0 |
| groups.lsrk | 38 | 1 | 1 |
| spread.lsrk | 36 | 4 | 0 |
| step.lsrk | 40 | 0 | 0 |
| owner.lsrk | 39 | 1 | 0 |

Seven of the eight new regression checks run through the named K
mutations. The eighth forces a real native growth refusal. Replacing
`if not ok: failed=true` with `if not ok: failed=false` in the
contribution method produced the following failure after restoring the
allocator.

```text
assertion failed: !s.contribute(0, 0, 1, &baseline).unwrap()
```

[The equivalences](mutation-survivors.tsv) include the previous seed's
unchanged comparisons. No sampled change timed out.

## Supplemental adapter sweep

A separate run compared 2,048 traces and 132,399 progress calls. The
reference and adapter streams both hashed to
`de5a35d2b9426e57cfc5bb611170093172121fb8e6c63333cb0647b44bf12171`.
These are 32 repetitions of the 64 shapes with different contribution
seeds. Some shapes do not consume random inputs. This is supplementary
to the committed vectors. From grid/sizing, reproduce with the same
environment as the main check.

```sh
python3 - <<'PY'
from pathlib import Path
import hashlib, os, shutil, sys
sys.path.insert(0,"oracle")
import check
from integration import overlay
dst=overlay(check.rust,check.build(),check.work)
probe=check.work/"oracle"
probe.mkdir()
shutil.copyfile("oracle/snapshot.rs",probe/"snapshot.rs")
s=Path("oracle/trace.rs").read_text()
(probe/"trace.rs").write_text(s.replace("let mut seed = 0x938a013u32;",
    "for trial in 0..32u32 { let mut seed = trial.wrapping_mul(2654435761);")+"}"+chr(10))
os.chdir(check.work)
ref=check.trace()
assert ref==check.trace(dst)
print(len(ref.splitlines()),hashlib.sha256(ref.encode()).hexdigest())
PY
```
