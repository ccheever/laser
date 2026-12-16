# Web drawing port

**All seven rows remain at rung 2, and no row was raised.** The three
source files are `partial` and the four test and fixture files are
`replayed`. Each source row still names Rust that no published seam
replaces yet; see "What still waits". The group lives in
``; see [coverage](coverage.csv),
[evidence](evidence.json) and the
[audit response](AUDIT-RESPONSE.md).

| Highest verified rung | Files | Rust lines |
|---|---:|---:|
| 1 only | 0 | 0 |
| 2, partial source | 3 | 1,064 |
| 2, replayed tests and fixtures | 4 | 1,361 |
| 3 or 4 | 0 | 0 |
| Total | 7 | 2,425 |

## Seams (STEER of 2026-12-16)

drawing.rs was the only row with seams to adopt (json-value and
publication-files). drawing_layout.rs (524 lines, the largest) needed
nothing from json-value: its serde work, the Layout signature, was
already in K. It waits on contract-session.

- **json-value, drawing.rs.** The adapter now passes
  `serde_json::to_vec` of the manifest. manifest.lsrk reads the keys and
  each row with base_pull (`web_draw_manifest_names`,
  `web_draw_manifest_row`). The adapter no longer walks the Value.
- **publication-files, drawing.rs.** publish.lsrk imports `WebFile` and
  `web_files_*` from shared/file_map.lsrk; nothing is copied or
  redeclared. `web_draw_publish_input` and `web_drawing_publish` make
  the `inputs` and `assets` inserts. The adapter converts with
  shared/adapter/file_map.rs (`flat`/`unflat`) and returns K's map.
- Evidence:
  - 199 Rust-harvested vectors (185 manifest, 8 input, 6 assets) pass on
    three arms and on wasm32.
  - 1,000,000 generated manifests (2,353,036 rows), 1,000,000 inserts
    and 1,000,000 publications show 0 differences.
  - The focused rung-3 run passes, and skipping any one of the four new
    entries fails a test.
- **Rows raised: none.** drawing.rs still holds:
  - plan access: shared/plan_view.lsrk has no surfaces table;
  - region selection (the regions group);
  - the resolve and read I/O (host-io);
  - wasmparser validation (wasm-parse);
  - the provenance key.

  These requests are under `## For the lead` in draw/NOTES.md.

## Audit (STEER v1) and the mutation sweep

- **F1.** The reader refused valid drawer modules. This is fixed:
  - 18 new vectors fail the old reader.
  - A seeded module grammar finds 861,884 differences against the old
    library and 0 against the new one.
- **F2.** The two heap-base refusals and the 2^32−1 read boundary are
  guarded by tests.
- **kmutate on all 16 implementation files.** Each file got 40 faults
  (bytes.lsrk has 28 sites), run from frozen clones; signature and
  difference were swept again after their edits. Each survivor was
  rerun on the full replay, then:
  - refused by a new vector or test: 42 survivors;
  - recorded as equivalent with a reason: 29;
  - disclosed as untested: 9. These are out-of-space branches of
    unbounded scratch arenas, the exact 2^32−1-byte stored map, and one
    malformed table no host sends.

  The per-file table is in AUDIT-RESPONSE.md and the reasons are in
  mutation-survivors.tsv. The check now fails on any survivor that file
  does not record.
- **Wrong answers the sweep found, each fixed after its Rust vector:**
  - An ignored field with a trailing comma: serde_json says "expected
    value" or "key must be a string".
  - A third element in the legacy signature array: serde_json says
    "trailing characters".

  Missing vectors were also added: a last LEB byte of 0x40; modes 2–5
  of web_draw_selected; step 0 and step 3 request texts; and the
  refusals of malformed file-job completions, selection tables and
  manifests.
- check.sh names no lane or absolute path. All K is committed.
  `./check.sh k` with RUST_TREE unset passes 1,015 of 1,015.

## Checks at compiler 3214567e (one `./check.sh`, 1,692 s, exit 1 by design)

- **Rung 1:** native64 and wasm32 build and verify with Lean, each with
  1,820 approved sites and 779 residual checks.
- **Rung 2:**
  - 985 Rust rows were regenerated and match the committed set.
  - 1,015 replay tests pass on native -O3, ASan/UBSan and Pilot.
  - wasm32 passes 1,782 calls.
  - 10,202,010 strict generated comparisons agree.
  - 25 seeded edits are refused. The 50-fault in-check sample refuses
    49; the 50th (difference.lsrk:135) is recorded as equivalent.
  - The case replay has 113 distinct pairs from 435 Rust calls, with 143
    passes per arm and 226 wasm calls.
- **Rung 3:**
  - The draw cases pass 21/21 and the dependent tests 7/7.
  - All 21 K entries fail a case when skipped.
  - The web suite gives 1,033 passed, 51 failed and 250 ignored. The 51
    are the 50 stock failures plus
    every_browser_fixture_script_parses_without_a_browser. That test
    fails on the unmodified Rust tree too, because rolldown has no native
    binding on this machine; the check reruns it there and keeps the
    output.
- **Edited signatures:**
  - 1,000,000 inputs, 0 decision differences.
  - 12,990 different serde_json texts (32,835 before the fixes). The
    check counts these as a failure.
- **Benchmark:** seven pairs of 500 viewport turns. Median K is 65.3 ms
  against 7.9 ms for Rust (ratio 9.4×, range 6.5–14.0×), and peak RSS is
  12 MiB for both. The machine was at load average ~160, so treat these
  timings as noisy.

## What still waits (blockers)

- **drawing.rs:**
  - plan-view surfaces;
  - host-io (resolve and read);
  - wasm-parse (validate_all before the K reader);
  - the provenance key;
  - region and census callbacks;
  - a chunked publication path for files over one u32 slice.
- **drawing_layout.rs:**
  - contract-session (Contract compiler, SourceMap);
  - serde_json diagnostic texts for malformed signatures (12,990 per
    million edited inputs, plus 2 failing repro cases).
- **drawing_module.rs:** wasm-parse (general validation and its error
  texts).
- **Disclosed and not tested:** out of space inside a legacy list is
  reported as the ListItem diagnostic; this needs memory exhaustion.
- **Compiler parity, reported in NOTES.md:** writing an arena element
  past its length traps on Pilot but not on the native arms (reproducer
  scratch/oob/oob.lsrk).
