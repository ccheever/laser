# Grid axis sizing

The frame owns an independent axis per pass. It supplies resolved tracks,
a loan of the placement owner for coverage deltas, child contributions and
configuration. It charges before
each step and discards the whole draft on cancellation or trap. An ordinary
length refusal returns its diagnostic without publishing a track; the
draft stays readable and requests the same line again, as Rust's does.
No loan survives a call.

| Rust in sizing.rs | K | Owner |
|---|---|---|
| Progress | GdProgress | Caller receives Refused, Continue, Collect(index) or Done by value |
| ContributionNeed | GD_SZ_NONE, GD_SZ_MIN_ONLY, GD_SZ_FULL | Caller receives tag 0, 1 or 2 |
| AxisSizing, new | GdAxisSizing, gd_axis_sizing_new | Axis owns its cursor, prefixes, groups, baseline buckets, flex searches and positions |
| tracks, gap, inner | GdAxisSizing.tracks, count, gap, inner | Axis owns track rows, gap and computed result |
| ratio_minimum, fit_range, cyclic_percentages | ratio_minimum, has_fit, fit_start, fit_end, cyclic_percentages | Frame sets options before initialization. Axis accumulates cycles |
| intrinsic_or_flexible | gd_axis_sizing_intrinsic_or_flexible | Read two prefix endpoints |
| contribution_need | gd_axis_sizing_contribution_need | Read two prefix endpoints |
| contribution | gd_axis_sizing_contribution | Axis copies and groups one input |
| needs_definite_pass | gd_axis_sizing_needs_definite_pass | Frame decides whether to restart |
| area | gd_axis_sizing_area | Borrow positioned tracks, return GdArea |
| track_span | gd_axis_sizing_track_span | Return optional pair of i64 edges |
| positioned_edge | gd_axis_sizing_positioned_edge | Return optional saturated unit |
| step | gd_axis_sizing_step | Advance one phase operation. Track provider resolves lengths. Sizing owns the spread draft and planned increases |
| finalize_simple_tracks | gd_finalize_simple_tracks | Position every supplied track synchronously, including collapsed rows, and return inner size |

Run `./check.sh` with the environment in PORTING.md. The differential
reference is the pinned grid crate. Integration replaces sizing.rs in
a disposable copy, installs the place group's K placement with the lead's
coverage loan (`shared/coverage.lsrk`, `shared/lookup.lsrk`) and keeps the
original grid and block tests. The frame lends that placement to sizing.

## Running the checks

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`
to absolute paths. For the reference runs set `RUST_TREE` and select the
toolchain in its rust-toolchain.toml. Supply the running compiler's revision
in `K_PIN` or `LASER_PIN`. The driver reads the Rust revision from Git or
uses `EXACT3_PIN` for a snapshot without Git metadata. It records the
compiler binary hash and the result of `rustc --version`. The script
disables Cargo release LTO so the standalone drivers can link the rlibs.
The commands use Python 3.9 or newer, Node, Clang, ar, system time and an offline
Cargo cache. Each invocation prints its fresh output directory or file
under the target directory. The checked-in results are snapshots.

* `./check.sh build` builds the optimized native owner with Lean and
  verifies the join with the vendored layout API. It needs no Rust tree.
* `./check.sh` checks the committed vectors against Rust, runs the
  three-arm replay, both Wasm replays and negative tests, then runs grid and
  block through the adapter. It compares an ignored block failure to the
  pinned reference and writes a new evidence.json under the target.
* `./check.sh bench` prints the paired job samples and saves bench.csv
  and bench.json under the target. See [the study](research.md).

The [audit response](AUDIT-RESPONSE.md) explains the debug and release
vectors, the runtime call checks, injected allocation failure and the
two Wasm builds. [REPORT.md](REPORT.md) summarizes the recorded run.

The check also compares Rust with the adapter over K on one million
generated `finalize_simple_tracks` inputs and one million generated axes,
in all four settings of debug assertions and overflow checks, set
independently. After every call, including a caught panic or a refusal,
it compares what the caller can still read: the finalizer's rows, and
the axis's public fields and every query. It links the same sweep to a K
owner whose outputs are altered and requires that run to fail. The edge
vectors run in the same four settings. The replay in `oracle/cases.rs`
checks 25 exported sweep cases against the K owner alone. See
[the audit response](AUDIT-RESPONSE.md#fourth-audit-laser-03cc7428-compiler-3214567e-f1-to-f6).

Rust's integer overflow follows overflow checks, which stable Rust cannot
name in `cfg`. K stops at the first Rust operation that overflows, with
Rust's state at that point, and reports which operation it is. The adapter
then performs that operation with Rust's own operator: with overflow
checks it panics as the original does; otherwise it wraps and K resumes
the same step with wrapping arithmetic. The adapter keeps no state
between calls.

For independent fault discovery, sample kmutate faults in each file whose
K or vectors changed. The fast stage replays the native K tests and refuses
most faults. A fault that passes it also runs the generated owner tests:

```sh
cd examples/exact3/layout/grid
for f in flex step owner groups axis spread; do
  kmutate sizing/$f.lsrk --root . --max 40 --jobs 2 --seed 13 --timeout 300 \
    --fast 'cd sizing && python3 oracle/mutate.py >/dev/null 2>&1' \
    --run 'cd sizing && python3 oracle/mutate.py >/dev/null 2>&1 && python3 oracle/mutate.py owner >/dev/null 2>&1'
done
```

The earlier exhaustive runs (seed 11, every fault) are kept with their
trees.
Every surviving fault is either a row of `oracle/mutations.tsv` with the
K test that refuses it, a case of the owner tests, or an equivalence in
[mutation-survivors.tsv](mutation-survivors.tsv).
[kmutate-runs.tsv](oracle/kmutate-runs.tsv) records each run of each
file with the hashes of the file, the joined K, the tests, the compiler
pin and binary, and [kmutate-survivors.tsv](oracle/kmutate-survivors.tsv)
its survivors.

The lead's [plan](../PLAN.md) defines the exchange fields. [NOTES.md](NOTES.md)
lists the source order, call contract and shared track helpers.
`GdSizing` owns the native arenas. Destroying the generated session slot
discards a suspended or refused draft. On a trap the work charge is
unknown. Rust owns the enclosing job, diagnostic slot and session handle.
It forwards only the requested line to the original repeat and track
providers. It reads each requested line's coverage from the K placement
owner with `covered_line` and forwards the reply, absent or a stored
delta; K decides that an absent line adds zero and sums the deltas. The
harness drivers built on the stock sources lend their own map through
[oracle/lend.rs](oracle/lend.rs). K decides which line,
whether to collapse it, and every transition. Rust forwards collection
answers, debug work counts and simple output rows. No original sizing
body is linked in the overlay. Placement and repeat run the place
group's adapters. Other grid modules remain Rust.

The arena length limit is INT32_MAX. A resumable axis reserves one
prefix row and accepts up to 2,147,483,646 tracks. The synchronous path
accepts one more. Item counts are u64, as Rust's usize is on this host.
Row indices are checked before conversion to u32. An empty contribution
span is filed in a length-0 group as in Rust, and so is a reversed one,
whose `Range::len` is 0. Across flexible tracks a reversed span joins the
flexible group, as in Rust. Its spread then stops on Rust's usize
`end - first`, which panics with overflow checks. Without them it scans on
until the space is spent or it indexes past the tracks. Its fraction
search also walks past the end. Wherever Rust indexes past a row, K
reports the row's length and the index (`fault()`). The adapter then
performs that index, so the panic is Rust's, with Rust's message.
Rust uses usize for collections and can express larger inputs. The
bridge exposes the track and gap state through K operations. Other grid
modules do not access the `tracks` and `gap` fields directly.

Production totals 1,267 K lines including the standalone owner. The
adapter has 381 Rust lines. Oracle scaffolding excluding that adapter
and recorded data totals 4,611 lines across Rust, Python, K, C and
JavaScript. The shell entry adds eight lines. All harness and adapter
lines are excluded from port totals.
