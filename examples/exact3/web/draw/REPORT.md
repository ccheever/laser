# Web drawing port

All seven assigned files have rung 2 evidence. No row reached rung 3.

| Kind | Files | Rust lines | Status |
|---|---:|---:|---|
| Source | 3 | 1,064 | Partial |
| Tests and compiled fixtures | 4 | 1,361 | Replayed |
| Total | 7 | 2,425 | Rung 2 |

The current port owns checked layouts, seal comparison, declaration
generation, drawer-specific Wasm checks, custom section removal, writer
selection, carrier and asset bytes, canvas projection, hook substitution
and the file request sequence. No source file is counted complete.

## Checks

* Both Lean builds approved 1,417 sites and kept 627 runtime checks each.
* The portable corpus passed 416/416 on each of native O3, ASan/UBSan
  and Pilot. The captured tests passed 126/126 on each arm. Both counts
  include the same 13 private tests. Wasm passed 783 and 226 calls.
* All 4,801,340 generated native pairs matched. The targeted checks
  refused 16 edits. The separate kmutate sample refused 42 of 42.
* The updated adapter passed 21 focused tests, including the ignored
  drawing publications, and seven exact-web-bake tests. Twenty focused
  tests reached K. The native map-body check runs independently.
* In the initial full web run across 86 test targets, library and
  doctests, 1,033 passed, 51 failed and 250 were ignored. All 50 stock
  failure names recurred. The additional world-bundle failure passed
  with the same binary after the scratch symlink was resolved.
* The seven paired samples gave median times of 95.35 ms for K and
  7.99 ms for Rust per 500 turns. Both median peak RSS values were 12 MiB.

## Limits

The original Contract compiler and SourceMap, plan traversal and
selection predicate, manifest decoding, region and census callbacks
and publication maps remain in Rust. K handles checked shapes but
does not reproduce arbitrary recursive serde inputs or all diagnostics.
The core module reader depends on general Wasm validation by wasmparser
and handles a subset of type forms. File effects use a synchronous
host. A file larger than the u32 transfer limit is refused.

The complete linked run preceded the revised file protocol. The
focused tests and dependent were rerun with that protocol. Full web
failures include unavailable build tools and denied socket operations.
See evidence.json for current staged checks, integration.json for the
initial run and oracle/failures for failure output. The default check
runs the full gate on the current code and propagates failures.
