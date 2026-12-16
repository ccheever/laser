# Grid tracks and placement

Run ./check.sh here using the [parent](../README.md) environment.
See the [call contracts](NOTES.md) and [file ledger](coverage.csv).
From the parent, repeat the following for each source listed in
SOURCES.txt to exercise extra changes.

```
kmutate grid/placement.lsrk --root . --run 'python3 -B grid/oracle/run.py'
```

The placement reader consumes raw UTF-8. It skips whitespace
and comments, decodes CSS escapes and parses line numbers, names
and spans. K handles default ends and canonical serialization.
The flow and item alignment readers share the name scanner.

Track lists are tokenized by cssparser in the Rust bridge. K
classifies decoded token names, parses lists and named boundaries,
counts repeats, validates sizing combinations and writes scalar
lengths. A rem or math request carries the original CSS range
to the calculation reader. The host constructs the public Rust
values. It retains list punctuation, checks already constructed
Rust templates, dispatches row writes and manages the Wasm link.
Neither hashed input is overwritten. The disposable crate selects
k_grid.rs and grid/k_parse.rs for its integrated modules.

The native differential compares authored and canonical track
lists with the stock entry points, including the names and
canonical text of each math request. The fixed K replay checks
normalized track events and the separate UTF-8 readers. The
integrated example also compares final template CSS. The token
transport and typed adapters use 260 Rust lines. Fixed and
generated oracle examples and shared helpers use 651 more.
Scaffolding is excluded from the ledger.

With the same CARGO_TARGET_DIR after a group check, run
`python3 -B extra/run.py` from this directory for all five-part
combinations of 18 short fragments. This optional Rust oracle
adds 59 lines. It compares raw placement, canonical output, words,
identifier validity and identifier serialization with the stock
parser using the same compiled bindings.

Run `python3 -B extra/progress.py` in the same environment to
reproduce the three stalls as wrong cursor values. It runs
the single progress probe so each change fails before the next
loop can consume a non-advancing index.

## Grid interface and ownership

This group extends the existing rung 3 slice. The following map includes
the planned raw reader, snapshot and dispatch work. See coverage.csv
for the supported subset at each commit.

| Rust item | K interface | Owner |
| --- | --- | --- |
| GridTrackMin, GridTrackMax, GridFitContent | KsGridBreadth, ks_grid_breadth | Track list holds binary32 bits or a comparison key. |
| GridTrack | KsGridTrack, ks_grid_track | Track list holds the tag and adjacent breadths for minmax. |
| GridRepeatCount | KsGridRepeatCount, ks_grid_repeat | Repeat stores a fixed count or an automatic tag. |
| GridRepeat (count, tracks, line_names), GridTrackComponent | KsGridRepeat, KsGridTrackComponent, ks_grid_template | The event range owns ordered components, fragments and line-name spans. |
| GridTracks, default, from_tracks, equal | KsGridTracks, ks_grid_tracks_from_tracks, ks_grid_tracks_equal | The snapshot owns the event prefix, referenced UTF-8 and cached CSS. |
| GridTracks::parse, parse_wire, parse::tracks | ks_grid_tracks_parse, ks_grid_tracks_parse_wire, ks_grid_scan | The reader stages tokens, spans and events until the list and calculations succeed. The calc owner retains trees. |
| GridTracks::css, storage_len | ks_grid_tracks_css, ks_grid_tracks_storage_len | The writer counts bytes even on short output. Storage counts the unexpanded snapshot. |
| GridTracks::is_finite, is_valid, reads_rem | ks_grid_tracks_is_finite, ks_grid_tracks_is_valid, ks_grid_tracks_reads_rem | The snapshot retains dependency flags until the final read. |
| GridTracks::components, line_names | ks_grid_tracks_components, ks_grid_tracks_line_names | The snapshot lends component and name ranges. Rust callers require a typed projection. |
| GridLine, is_valid | KsGridLine, ks_grid_valid_line | One four-word edge refers to decoded UTF-8. |
| GridPlacement (start, end), default, parse, from_lines | KsGridPlacement, ks_grid_placement, ks_grid_placement_from_lines | A placement owns two edges and names. |
| GridPlacement::css, is_valid | ks_grid_css, ks_grid_placement_is_valid | The writer borrows edges, the caller owns output. |
| link, set_dynamic, decode, encode | ks_style_grid_link, ks_grid_route, ks_grid_next | The style session owns the link bit, row storage and wire cursors. Grid selects operations in mask order. |

The grid timing workload will parse authored templates, read canonical CSS,
storage and validity, then release each value. Compare all results before
timing. Alternate optimized stock and overlay samples after warmup, include
a second stock run and record peak process RSS and paired median changes.
