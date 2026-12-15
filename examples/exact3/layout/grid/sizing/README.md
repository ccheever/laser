# Grid axis sizing

The frame owns an independent axis per pass. It supplies resolved tracks,
a loan of the placement owner for coverage deltas, child contributions and
configuration. It charges before
each step and discards the whole draft on cancellation or trap. An ordinary
length refusal returns its diagnostic without publishing a track. The
frame can retry with a fresh axis. No loan survives a call.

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
in a release build and again in a debug build. It links the same sweep to
a K owner whose outputs are altered and requires that run to fail. The
replay in `oracle/cases.rs` checks 25 exported sweep cases against the K
owner alone. See [the audit response](AUDIT-RESPONSE.md#g7-saturated-flex-weights-in-release).

For independent fault discovery, run every kmutate fault in each file.
Each invocation rejoins the copied K files, runs the native K replay and
then the generated owner tests:

```sh
cd examples/exact3/layout/grid
for f in flex step owner spread groups axis; do
  kmutate sizing/$f.lsrk --root . --max 100000 --jobs 4 --seed 11 --timeout 300 \
    --run 'cd sizing && python3 oracle/mutate.py >/dev/null 2>&1 && python3 oracle/mutate.py owner >/dev/null 2>&1'
done
```

Every surviving fault is either a row of `oracle/mutations.tsv` with the
K test that refuses it, or an equivalence in
[mutation-survivors.tsv](mutation-survivors.tsv).

The lead's [plan](../PLAN.md) defines the exchange fields. [NOTES.md](NOTES.md)
lists the source order, call contract and shared track helpers.
`GdSizing` owns the native arenas. Destroying the generated session slot
discards a suspended or refused draft. On a trap the work charge is
unknown. Rust owns the enclosing job, diagnostic slot and session handle.
It forwards only the requested line to the original repeat and track
providers. It reads each requested line's coverage delta from the K
placement owner with `covered_line`; an absent line contributes zero. The
harness drivers built on the stock sources lend their own map through
[oracle/lend.rs](oracle/lend.rs). K decides which line,
whether to collapse it, and every transition. Rust forwards collection
answers, debug work counts and simple output rows. No original sizing
body is linked in the overlay. Placement and repeat run the place
group's adapters. Other grid modules remain Rust.

The arena length limit is INT32_MAX. A resumable axis reserves one
prefix row and accepts up to 2,147,483,646 tracks. The synchronous path
accepts one more. Item counts and row indices are checked before
conversion to u32. K refuses an empty or reversed span passed to
contribution, and the adapter then panics. Rust files such a span in a
length-0 group. The grid never sends one: it asks for a contribution
only when contribution_need is not None, which an empty span never is,
and placement spans satisfy start < end. Rust uses usize for collections and can express
larger inputs. The bridge exposes the track and gap state through K
operations. Other grid modules do not access those fields directly.

Production totals 1,026 K lines including the standalone owner. The
adapter has 322 Rust lines. Oracle scaffolding excluding that adapter
and recorded data totals 3,753 lines across Rust, Python, K, C and
JavaScript. The shell entry adds eight lines. All harness and adapter
lines are excluded from port totals.
