# Grid axis sizing

The frame owns an independent axis per pass. It supplies resolved tracks,
coverage deltas, child contributions and configuration. It charges before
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
a disposable copy and keeps the original grid and block tests.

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

For independent fault discovery, run the following from this directory.
Each invocation rejoins the copied K files and compares the committed
answers. The owner command uses the generated Rust session bindings.
The other five commands run the native replay from Laser's emitted C.
The ordinary check also runs the seeded regressions on all three arms.

```sh
for f in $(cat SOURCES) owner.lsrk; do
    cmd='cd sizing && python3 oracle/mutate.py'
    if [ "$f" = owner.lsrk ]; then cmd="$cmd owner"; fi
    kmutate "$PWD/$f" --root "$(cd .. && pwd)" --seed 5 --run "$cmd" --out "$CARGO_TARGET_DIR/$f.tsv"
done
```

The lead's [plan](../PLAN.md) defines the exchange fields. [NOTES.md](NOTES.md)
lists the source order, call contract and shared track helpers.
`GdSizing` owns the native arenas. Destroying the generated session slot
discards a suspended or refused draft. On a trap the work charge is
unknown. Rust owns the enclosing job, diagnostic slot and session handle.
It forwards only the requested line to the original repeat and track
providers and borrows coverage from placement. K decides which line,
whether to collapse it, and every transition. Rust forwards collection
answers, debug work counts and simple output rows. No original sizing
body is linked in the overlay. Other grid modules remain Rust.

The arena length limit is INT32_MAX. A resumable axis reserves one
prefix row and accepts up to 2,147,483,646 tracks. The synchronous path
accepts one more. Item counts and row indices are checked before
conversion to u32. Rust uses usize for collections and can express
larger inputs. The bridge exposes the track and gap state through K
operations. Other grid modules do not access those fields directly.

Production totals 971 K lines including the standalone owner. The
adapter has 323 Rust lines. Oracle scaffolding excluding that adapter
and recorded data totals 2,093 lines across Rust, Python, K, C and
JavaScript. The shell entry adds eight lines. All harness and adapter
lines are excluded from port totals.
