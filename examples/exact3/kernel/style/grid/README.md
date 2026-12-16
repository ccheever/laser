# Grid tracks and placement

Run `./check.sh` with the [parent environment](../README.md) and a
dedicated CARGO_TARGET_DIR. It uses the lead’s locked workspace,
verification, generated bindings, Wasm runner and calc overlay. The
default scope is the grid and calc providers. See [evidence](evidence.json),
[coverage](coverage.csv), [contracts](NOTES.md) and [results](research.md).

* `./check.sh build` builds the native archive and Wasm without the Rust tree.
* `./check.sh vectors` refreshes fixed answers from the stock Rust example.
* `./check.sh bench` compares release builds on ten templates. It records
  answers, paired times and process peak RSS in [baseline.json](baseline.json).
* `./check.sh joined build` asks the parent to check the whole assembly.
  Its shared ledger lookup currently fails before compilation. See the
  [independent composition check](research.md#independent-composition).
* `python3 -B extra/run.py` after the default check compares every five-part
  sequence from 18 fragments against Rust.

The default run replays fixed vectors, checks 801 binary64 powers against libm,
compares generated cases with stock Rust, exercises both Rust suites
with and without the K adapter,
and disables each directly called grid binding in turn. A second
probe requires a changed K result to affect a public observation.
It rejects the substitution when a stock answer masks that change. It seeds individual
faults from oracle/mutations.tsv and checks the recorded bounded sweeps
against the source and test hashes. A successful fault run is reusable
under ks-build only with the same inputs, scripts and compiler. A clean
target repeats it. To regenerate the 40-fault sweeps, run from the parent
directory with the pinned compiler revision in K_PIN.

```sh
for unit in rows store; do
    python3 -B grid/oracle/arena.py "$unit"
done
```

The other seven files have unchanged source and vectors. Their original
receipts are pinned in oracle/sweeps/history.json. Reproduce them at the
recorded commit. The Wasm boundary probe in oracle/guards.py replays
four surviving changes with an over-limit field and invalid inputs.

The three cursor probes in extra/progress.py inspect the first step
of a malformed parse before it can stall. Reasons for equivalent
changes are in [mutation-survivors.tsv](mutation-survivors.tsv).

## Grid interface and ownership

The Ks names below identify the shared schema. The grid ABI passes
packed events and spans, and uses KsGridTracks as the header of a typed table.
Its callers keep the associated arrays alive through the final read.

K consumes raw UTF-8, handles escapes, numbers and comments, and emits
checked events with line positions and fragment counts. It calls the
calc owner for authored and canonical trees. K computes placement and
track CSS, flags and storage, and controls row order and enum admission.
The native Rust projection allocates buffers, materializes the public
enums and comparison handles and invokes the other groups’ style and
wire methods. The host retains the borrowed Rust view. Wasm tests cover
the K library. The Rust web grammar table still needs session integration.

| Rust item | K interface | Owner |
| --- | --- | --- |
| GridTrackMin, GridTrackMax, GridFitContent | KsGridBreadth, ks_grid_breadth | Track list holds binary32 bits or a comparison key. |
| GridTrack | KsGridTrack, ks_grid_track | Track list holds the tag and adjacent breadths for minmax. |
| GridRepeatCount | KsGridRepeatCount, ks_grid_repeat | Repeat stores a fixed count or an automatic tag. |
| GridRepeat (count, tracks, line_names), GridTrackComponent | KsGridRepeat, KsGridTrackComponent, ks_grid_template | The event range owns ordered components, fragments and line-name spans. |
| GridTracks, default, from_tracks, equal | KsGridTracks, ks_grid_store, ks_grid_tracks_from_tracks, ks_grid_tracks_equal | K sizes and fills the typed snapshot, names and CSS. Native Rust lends the public component projection. |
| GridTracks::parse, parse_wire, parse::tracks | ks_grid_tracks_parse, ks_grid_tracks_parse_wire, ks_grid_scan | The reader stages tokens, spans and events until the list and calculations succeed. The calc owner retains trees. |
| GridTracks::css, storage_len | ks_grid_tracks_css, ks_grid_tracks_storage_len | The writer counts bytes even on short output. Storage counts the unexpanded snapshot. |
| GridTracks::is_finite, is_valid, reads_rem | ks_grid_tracks_is_finite, ks_grid_tracks_is_valid, ks_grid_tracks_reads_rem | The snapshot retains dependency flags until the final read. |
| GridTracks::components, line_names | ks_grid_tracks_components, ks_grid_tracks_line_names | K indexes the boundaries. Rust lends the component slice and clones nested names. |
| GridLine, is_valid | KsGridLine, ks_grid_valid_line | One four-word edge refers to decoded UTF-8. |
| GridPlacement (start, end), default, parse, from_lines | KsGridPlacement, ks_grid_placement, ks_grid_placement_is_valid, ks_grid_css | Rust packs two edges directly for from_lines and holds defaults. K parses, validates and emits the pair. |
| GridPlacement::css, is_valid | ks_grid_css, ks_grid_placement_is_valid | The writer borrows edges, the caller owns output. |
| link, set_dynamic, decode, encode | ks_style_grid_link, ks_grid_input, ks_grid_route, ks_grid_advance, ks_grid_read_field, ks_grid_write_field | The style session owns the link bit, row storage and wire cursors. Grid checks framing, values and byte counts in mask order. |

## Scaffolding

The eight production modules total 850 lines. The native projection uses
416 Rust lines (admit, decode, edges, rows and snapshot) and 32 lines
of overlay installation. The fixed and generated examples, reference
helpers, lexical oracle, constructor cases and benchmark use another
913 Rust lines. There are 408 K replay lines, 578 other Python lines
in oracle, 23 shell lines and 110 lines of optional and cursor checks
in extra. These counts exclude data, generated bindings and shared
helpers. Only the two assigned source rows are in the ledger.
