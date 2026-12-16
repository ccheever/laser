# Corpus ledger handoff

The [independent audit](AUDIT-RESPONSE.md) confirmed main.rs and
shape.rs. Both are complete at rung 2. Four rows remain partial.
The [coverage table](coverage.csv) accounts for all assigned paths.

| Highest rung | Complete source | Partial source | Partial test | Total |
|---|---:|---:|---:|---:|
| 2 | 2 files, 121 lines | 3 files, 1,719 lines | 1 file, 146 lines | 6 files, 1,986 lines |

Rungs 1, 3 and 4 have zero rows as their highest rung. No test file
is fully replayed.

## What changed

The two joins now load the captures path constants and the shared
message owner. The shape tests cover a zero delta, image versus SVG
and empty image, depth jumps and malformed property spans. Recording
a diagnostic label of 2^32 exposed a Rust adapter panic. The label
now crosses the interface as u64. No tree lookup uses that value.
All ten added observations run through the original Rust key writer,
the K replay and the native adapter.

After the audit checkpoint I moved stored match enumeration to K.
Verification and refresh compare ordered seed slices produced by K
for stored and live matches. Rust keeps the backing vectors. The
private Rust test still supplies its original sets. The change removes
the intermediate Rust tree sets from both live paths.

## Verification

The default group command ran in a clean local checkout with LANE_ROOT
unset, RUST_TREE pointing to the pinned source and locked offline Cargo.
The run reused the lane's build cache. K pin `3214567e49a7c269f30b969994aa3e2fde1541a2`
and Rust 1.100.1 produced the [recorded evidence](evidence.json).
A separate replay passed with both tree variables unset. All 402
reharvested observations matched the committed bytes.

| Checkpoint | Tests per backend including Wasm | Named faults caught | Adapter bypasses caught |
|---|---:|---:|---:|
| Audit repairs | 536 | 65 | 33 |
| Ordered seed lists and declaration refusal | 538 | 67 | 34 |

The four backends were native O3, native ASan/UBSan, Pilot and Wasm.
The native library reported 2,835 approved and 1,307 residual sites.
Wasm replay reported 4,104 approved and 1,370 residual sites.
The connected library reported 5,637 approved and 2,585 residual
on native and 5,637 approved and 2,585 residual on Wasm.
Corpus tests visited 64 K symbols, including lc_ledger_members.

The four fresh samples caught 158 of 160 faults with zero timeouts.
Shape and witness_context caught 40 each. Ledger_batch and
representative_rows caught 39 each. The two remaining changes and the
three historical equivalents have [individual explanations](mutation-survivors.tsv).
The earlier two-fault samples remain separate from this total.

The generated comparison covered 19,000 trees, observations, witness
contexts and compact frame lists, 405 candidate sets, 14 declaration
tables, 18 stored representatives and 65,536 run and verdict probes.
A million iterations each covered command selection, differences, row
fields, floors, edits, UTF-8, HTML, cluster grammar, line scanning,
seed conversion and temporary extensions. Debug formatting also covered
all 1,112,064 Unicode scalars. No production function in this group
takes a floating-point parameter.

Eleven offline Rust bodies passed. Five read-only CLI comparisons
matched exit codes and diagnostic bytes. Substituting parser, dispatch,
exit or cluster-key results changed the compiled command or failed the
original Rust assertion. All 26 base copies matched snapshot 007 by content.

The scratch aggregate check joined 16 groups in 189 sources with 34
shared records. Both builds reported 11,117 approved and 4,031
residual sites. The shared suite passed 47 tests per backend.

Five paired strata scans gave medians of 52.25 ms for Rust and
111.42 ms for K including packing. Peak RSS was 106,752 KiB for
both processes. [Raw observations](bench.json) show the spread.

## Open rows and blockers

* **ledger.rs** still iterates captures and calls read_for in Rust.
  Rust holds file locks and executes filesystem operations. The
  shared held-out capture constructor expects 64 hex bytes where
  the producer emits 32. The digest reproduction still fails.
* **representatives.rs** uses host document storage, parse_frames
  and read_for. Wasm refuses to export an arena to the solver. The
  adapter passes slices. An internal solver needs the live jobs,
  registry, shaping and fragment providers in [NEEDS](../NEEDS.md).
* **reduce.rs** retains candidate documents and frame lists in Rust.
  The host invokes the solver and browser and publishes the file.
  Browser::start_for combines spawn and ready, capture combines
  write and read, and Drop suppresses wait errors.
* **reduce_tests.rs** has three passing offline cases. Both K
  startup-failure reproductions pass on the three laser test arms.
  The ignored test needs a pinned browser, Ahem and real geometry.

The partial paths still have Rust staging allocations, no chunking
above the u32 tape limit and incomplete substitution checks for live
loops. See [research](research.md) and [the four reproductions](README.md#reproductions).
The corpus binary has zero Cargo dependents. Parity exercises only the
box-page adapter. This does not establish rung 3.

## Suite failures

Stock and adapted Cargo each returned 101 on the corpus. Each passed
304 tests, including all 16 nonignored group tests, failed one and
ignored 130. Both parity runs passed 161, failed zero and ignored 39.
The failure was controls::paragraph_edges::paragraph_edges_match_the_browser.
The fixtures were left unchanged.

```
controls-paragraph-line-edges-differing.tsv is not the list the controls give; refresh it with EXACT_CONTROLS_REFRESH=1 and read the change
not kept: 8 rows
nested 2 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
kept and gone: 0 rows
```

The explicit ignored browser run failed before it could exercise the
live reduction. The browser test requires the pinned browser and Ahem.

```
error: Set EXACT_WPT_DIR to the pinned web-platform-tests checkout
called `Result::unwrap()` on an `Err` value: "browser exited before replying; see its diagnostic"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 432 filtered out
```

## Next steps

The shared owner can unblock held-out storage by aligning the digest
length with the producer. Once live solver calls and per-operation
browser completions are available, move capture iteration and the
remaining storage into the joined library and rerun the ignored case
with the pinned browser inputs. [The lead requests](NOTES.md) give
the exact boundaries. The fixture owner needs to review the eight
rows above independently of the adapter.

The final repository check passed on Linux. `npm run check` completed
in 31.37 seconds with 337 LLP documents, 2,475 references and zero
errors or unchecked references. This lane did not rerun on Darwin.
