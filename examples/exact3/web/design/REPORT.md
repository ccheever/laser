# Web design group

**No row advanced.** The shared K JSON functions now build the edit
and timing tables in web/src/tokens.rs. The [ledger](coverage.csv)
keeps this file partial. Keep shipping Rust. This run used compiler
3214567e and Exact3 fa6a2bcc.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 2 | 581 | token_edits.rs and token_shape.rs replayed |
| 1 | 1 | 1,110 | tokens.rs partial |
| 2 and above | 0 | 0 | No complete source row |

## What moved

[payload.lsrk](payload.lsrk) imports the published BaseJsonStep and
the base writers, number formatters and reader. No shared type was
copied or redeclared. K orders style keys, builds dial tuples, quotes
the digest and CSS, emits the two timing records, and reads the final
events. The edits group supplies the K fields of Shift. The Rust bridge
packs typed inputs and reconstructs the public serde_json::Value.
All six base files matched snapshot 007 by content.

The [audit response](AUDIT-RESPONSE.md) covers the earlier fixes for
byte positions, bounded route lookup, compacting script storage,
independent controls and evidence from the lead's assembler.

## Verification

- A sparse checkout built without the Rust tree. The standalone
  verification approved 504 sites and retained 366 runtime checks.
  Each of native O3, native ASan/UBSan, Pilot and Wasm passed 278 cases.
  Two additional scalar probes checked the live-size guards on all
  three native test arms.
- The four-group join resolved 29 design exports. Both native64 and
  wasm32 recorded 7,975 approvals and 4,481 runtime checks. All 189
  embed calls passed.
- The JSON oracle compared 1,000,000 generated tables and 1,000,519
  documents with serde_json 1.0.157. It also checked finite float bit
  patterns and a typed array nested 150 levels deep.
- All 290 private vectors matched. Dial and script checks covered
  one million cases each. Each of four Rust builds agreed on 1,000,072
  positions, including 9,865 panics in each overflow-checked build.
  Import tests compared one million edits and two million lookups.
  Style tests compared one million snapshots and one million paired
  edits. The error probe matched 155 messages from 31 forms.
- The three links observed 14 of 14, 24 of 24 and 38 of 38 adapter
  sites including supplemental probes. All 38 distinct entry controls
  rejected a substituted result. Removing the source decision failed
  the expected token_shape test. All four independent audit faults
  failed their named cases.
- Of 200 seeded faults across the five edited implementations, 199
  were refused and [one was equivalent](mutation-survivors.tsv).
  All 40 in each of range, scripts, lookup and storage were refused.
  The eight unchanged files retain 80 historical refusals on 335a4d45.
- The scoped and native owner runs each passed 11 token unit tests
  with one ignored. The extra captures passed five tests per run.
  All 169 public observations matched stock byte for byte. The separate
  stock, broad, scoped and owner probes passed 3, 3, 3 and 4 cases.

## Unmodified Rust tests

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Assigned tests, stock and each of three links | 4 | 1 | 0 |
| exact-web-routes-check, stock and linked | 85 | 6 | 21 |
| Full web, linked | 1,038 | 46 | 250 |
| Full web, each of two stock runs | 1,037 | 47 | 250 |

All red suites returned Cargo exit 101. The resident helper assertion
at token_edits.rs:463 saw zero copies of host-edit-ranges.js instead of
one in both stock and linked builds. All six dependent diagnostics
matched. Across 88 web targets, the first stock run reproduced every
linked failure. Of 46 common failures, 45 normalized diagnostics matched.
The seeded_text_geometry timeout included different build progress.

The [first stock run](oracle/failures/stock-web-first.txt) also failed
every_mechanism_and_pair_publishes at mechanism_matrix.rs:208. It
reported BadColor for conditional-region+design-mode and counted 2,700
of 2,701. The linked build passed this case. The strict count comparison
failed. The [second full stock run](oracle/failures/stock-web.txt)
reported the same totals and failure names. The pair in its BadColor
diagnostic changed to event-multiple+design-mode. The full linked
failure set is a proper subset of stock. The [comparison](oracle/failures/comparison.txt)
exits 1 and the recorded evidence retains the mismatched fields.

The [isolated rerun](oracle/matrix.json) passed on stock and linked
builds. It recorded no design adapter calls. The positive control on
the same link passed all three token_shape tests and reached ten
design sites including the JSON writer and reader. This establishes
variation in the stock test. It does not identify a cause or clear
the full-suite difference.

## Repository check

The combined npm run check exhausted its 60-second budget in the LLP
reference step. All four components passed individually. The cap tests
passed 22 of 22. The standalone metadata check found no errors or
unchecked references across 337 documents, 2,371 references and
66,370 files. [Gate output](oracle/failures/repository.txt) retains
the timeout and all four separate runs.

## What still blocks this row

- A typed Value can exceed the text reader's depth or change float
  bits through decimal conversion. Rust retains nulls, floats and
  subtrees from depth 120 until return. [Notes for the lead](NOTES.md)
  request a growable typed event stack and exact f64 transport.
- Contract sessions and host I/O still supply compilation, file reads,
  clocks, path and source backing. Rust owns Arc identities, assets,
  census and publication data, paint and dependency diagnostics.
  Design still needs the full prepare_checked and build_for results.
- The native owner ABI rejects [borrowed slice returns](repro/source_borrow.lsrk)
  and bounds individual loans at i32::MAX. Live table lengths use u32.
  A separate [variable-needle probe](repro/eq_at.json) still traps on
  Pilot for an overrun where native returns false. Design guards these
  lengths before calling eq_at.
- The public suite is red. The linked application runs only on native.
  No three-arm application comparison or integrated performance parity
  was established. The [paired measurements](research.md) show the
  edit table adapter took 10.60 times Rust, with 224 KiB extra process
  peak RSS. The native route owner took 15.55 times shipping Rust.
  The lane's reviewer restriction left all review seats open.

See [evidence](evidence.json), [failure outputs](oracle/failures/) and
[reproduction instructions](README.md).
