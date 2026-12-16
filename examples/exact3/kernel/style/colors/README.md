# Color parsing and wide tables

Run `./check.sh` here in the parent environment. The group's
[interface](NOTES.md) maps the [planned public items](../README.md)
to the current K calls. The check verifies the [sweep receipts](oracle/receipts.json)
against this compiler, the source, fixtures, recorded outcomes,
shared K and vendor bytes. Use the focused stage only after an input
changes. For a new row implementation with a matching test file use

```sh
export KS_STYLE_DIR="$(cd .. && pwd)"
unit=captures
kmutate "$unit.lsrk" --root . --max 40 --jobs 2 \
    --fast "python3 -B oracle/row_sweep.py $unit" \
    --run "python3 -B oracle/row_sweep.py $unit --full" \
    --out "$CARGO_TARGET_DIR/$unit.tsv"
```

Use oracle/sweep.py for color_parse, wide, profiled, profiles and
reclaim. For other units use oracle/row_sweep.py as above. The [sweep record](oracle/mutation-traces.tsv) reports individual
faults. See the [equivalence notes](mutation-survivors.tsv) for the ten
unchanged results and the [focused reruns](oracle/rechecks.txt) for
the 17 faults rejected after adding tests. Older sweeps are historical. See
[research](research.md) for the earlier wide corpus and the limits of
the hashes reconstructed from that work. To repeat the corrective
probes, save the individual sweep TSVs in a directory exported as S,
set TMPDIR to a scratch directory, and run the following from here.

```sh
export KS_STYLE_DIR="$(cd .. && pwd)"
KS_RECHECK="registry lifetime traversal marks scopes declarations" python3 -B oracle/recheck.py
python3 -B oracle/contract_fault.py
python3 -B oracle/counter_fault.py
```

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

The check compares 16,384 generated state transitions in independent
stock and integrated examples. Each of the four binary64 positions
also takes negative zero, both infinities, NaNs and subnormals. The
tests compare output bits and packed pixels. Each binding has its
own probe. The checker skips the call, then separately erases the
return and edited loans after a real call. It also compiles one
consumer per binding which discards the observed result in favor of
the same probe run against stock Rust. The second fault must then
lose its effect and the consumer must be rejected. Substitution is
at the probe's public observation boundary. Private K records have
no independent Rust ABI. For the three legacy methods the check
also builds each [replacement](direct.json) inside the actual adapter
and verifies that the unmodified Rust result masks a fault only in
that build. Six malformed table calls check the native contracts.

The differential harness has 808 Rust lines including access, probes
and helpers. The benchmark has 36 more. The Rust adapter has 822 lines.
The Python harness has 816 lines and K test fixtures have 1,197 lines.
The overlay retains Rust types, trait projections and host methods.
No scaffold is counted as ported code.

## Public interface and ownership

These are the group bindings used by the joined build. The [ledger](coverage.csv)
records how far each mapping has progressed. The host lends initialized
buffers, executes callbacks, delivers thread and guard events, serializes
access and transports Rust values across the boundary.

| Rust surface | K counterpart | State owner |
| --- | --- | --- |
| Color::parse, parse_hex, from_linear_srgb | ks_color_parse, ks_color_parse_hex, ks_color_from_linear_srgb | caller owns the returned pixel |
| Source::{Named,Icc}, ProfiledValue::{source,components,alpha,text} | KsSource, KsProfiledValue via ks_declare and ks_profile_publish | profile registry retains resolved source and canonical bytes |
| declarations, DeclarationScope, Drop | KsDeclared, KsDeclarationScope, ks_declare, ks_scope_open, ks_scope_current, ks_scope_close | K manages packed frames and the host delivers thread-local Drop |
| parse_profiled, profiled | ks_profile_parse, ks_profile_publish, ks_profile_read | append-only profile registry |
| WideValue::{light,dark,text,modern}, half, fallback | ks_wide_parse, ks_wide_appearance, ks_wide_fallback | immutable entry or captured snapshot |
| set_available, limited | ks_wide_next, ks_wide_available | host holds the boot callback, K orders requests |
| parse_written, parse_wide, wide | ks_wide_parse with legacy flag, ks_wide_room, ks_wide_publish, ks_wide_reference | wide registry owns text, slots and generations |
| Lookup, Values::{of,get,clone,default} | KsValues, ks_wide_capture, ks_capture_add, ks_capture_get | capture owns full keys and strong Rust ABI views independent of slot lifetime |
| Colors::colors, coloured | ks_colors_visit, ks_visit_rows, ks_visit_schema | typed row owner lends references, mark owns bits |
| Settle::settle | ks_visit_settle | exclusive paint owner replaces wide references |
| GRACE, SPAN, used, refusals | KS_WIDE_GRACE, KS_WIDE_SPAN, ks_wide_status | registry |
| WideMark::{default,color,slot,slots,union} | zeroed mark words, ks_colors_visit, ks_wide_mark, ks_wide_slots, ks_wide_union | holder or temporary visitor |
| Holder::{new,default,publish,needed,drop} | KsWideTable, KsWideThread, ks_wide_room, ks_wide_hold, ks_wide_status | registry retains creator thread and published marks |
| Batch::{open,drop}, Keep::{of,default,clone,eq,drop} | ks_wide_hold, empty token zero, Rust equality ignores tokens | registry owns independent batches and keep marks |
| WideMark Debug and diagnostics | ks_wide_message, ks_wide_stale | host delivers bytes and debug assertion |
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
