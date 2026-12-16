# Color parsing and wide tables

Run `./check.sh` here in the parent environment. The group's
[interface](NOTES.md) maps the [planned public items](../README.md)
to the current K calls. For a fresh mutation sweep from this directory,
replace the unit with any stem in SOURCES.txt.

```sh
export KS_STYLE_DIR="$(cd .. && pwd)"
unit=wide
kmutate "$unit.lsrk" --root . --max 40 --jobs 2 \
    --run "python3 -B oracle/sweep.py $unit" --out "$CARGO_TARGET_DIR/$unit.tsv"
```

The [sweep record](oracle/mutation-traces.tsv) reports individual faults.
The [equivalence notes](mutation-survivors.tsv) cover each survivor.
These are observations, separate from the seeded mutations and skipped
bindings checked on each full run.

K uses the unchanged Exact3 SVG parser for hex and legacy sRGB
and the color provider for CSS components, conversions, profile
metadata and serialization. The Rust dependency calls libm 0.2.16
itself. The K provider implements those pinned transfers.
The comparison checks the packed RGBA value, space, missing
components, binary64 channels including signed zeros, profile
source ordinal, narrowed binary32 profile channels, CSS bytes
and refusals. In the nonfinite linear conversion tests, the
result under comparison is an integer pixel.

K owns profile equality, canonical payload bytes, wide hash chains,
slot generation, mark union, free lists, sweep compaction, holder and
batch state, stale suppression and packed paint edits. The host supplies
thread identity, TLS and unwinding, mutexes, boot callbacks, logging,
borrowed backing growth and strong references for the public Rust views.
Generic Rust visitors still project composite rows. The K-only snapshot
and shadow bridges use the lead's typed references directly. See
[coverage](coverage.csv) for per-file ownership.

The 1,651 fixed vectors include test literals and edge cases. The
corpus covers precomputed declaration scopes, duplicate
ICC names, profile shadowing, masks, table saturation, fallback,
slot reuse and capture. The generated check uses one million
inputs for each of the five parsers. The generator also sends
invalid single bytes to the candidate. See the independent seeded
faults in oracle/mutations.tsv and the skipped-call audit in the
parent check.

The differential harness has 459 lines of Rust including its
reference helper and private test access. The benchmark has 36 lines.
The Rust adapter has 550 lines. The overlay also retains Rust types,
trait projections and host methods named in the ledger. No scaffold
is counted as ported code.

## Public interface and ownership

These are the group bindings used by the joined build. The [ledger](coverage.csv)
records how far each mapping has progressed. The host lends initialized
buffers, executes callbacks, delivers thread and guard events, serializes
access and transports Rust values across the boundary.

| Rust surface | K counterpart | State owner |
| --- | --- | --- |
| Color::parse, parse_hex, from_linear_srgb | ks_color_parse, ks_color_parse_hex, ks_color_from_linear_srgb | caller owns the returned pixel |
| Source::{Named,Icc}, ProfiledValue::{source,components,alpha,text} | KsSource, KsProfiledValue via ks_profile_parse and ks_profile_intern | profile registry retains resolved source and canonical bytes |
| declarations, DeclarationScope, Drop | ks_profile_scope | per-thread session owns current and saved declarations |
| parse_profiled, profiled | ks_profile_parse, ks_profile_intern, ks_profile_read | append-only profile registry |
| WideValue::{light,dark,text,modern}, half, fallback | KsWideValue via ks_wide_parse, ks_wide_half, ks_wide_clip, ks_settle_color | immutable entry or captured snapshot |
| set_available, limited | ks_wide_request | host holds the boot callback, K orders requests |
| parse_written, parse_wide, wide | ks_wide_parse with legacy flag, ks_wide_intern, ks_wide_lookup | wide registry owns text, slots and generations |
| Lookup, Values::{of,get,clone,default} | KsValues, ks_values_of, ks_values_find | capture owns full keys and strong Rust ABI views independent of slot lifetime |
| Colors::colors, coloured | ks_colors_visit, ks_style_coloured | typed row owner lends references, mark owns bits |
| Settle::settle | ks_settle_color | exclusive paint owner replaces wide references |
| GRACE, SPAN, used, refusals | KS_WIDE_GRACE, KS_WIDE_SPAN, ks_wide_table state words 1 and 2 | registry |
| WideMark::{default,color,slot,slots,union} | zeroed KsWideMark range, ks_colors_visit, ks_wide_mark, ks_wide_slots, ks_wide_union | holder or temporary visitor |
| Holder::{new,default,publish,needed,drop} | ks_wide_hold and live count | registry retains creator thread and published marks |
| Batch::{open,drop}, Keep::{of,default,clone,eq,drop} | ks_wide_hold, empty token zero, equality ignores tokens | registry owns independent batches and keep marks |
| wide reexports of marks and reclaim | same definitions above | same owners |

The primary color workload is repeated parse, intern, lookup and CSS
readback with hits, invalid inputs, pairs and profiles. Compare release
stock against the release adapter, check every output before timing,
alternate execution order, include a repeated stock control and record
paired medians, spread and process peak RSS. No replacement decision
follows from this shared-machine baseline.

Run `./check.sh` for this overlay, `./check.sh build` for K alone,
`./check.sh bench` for the color workload and `./check.sh crate` for
the lead's combined check. All outputs other than evidence and the
benchmark record use CARGO_TARGET_DIR and LASER_CACHE_DIR. Supply
RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_PIN, EXACT3_PIN and the
pinned RUSTUP_TOOLCHAIN from the port environment.
