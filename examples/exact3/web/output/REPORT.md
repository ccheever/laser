# Web output lane

Experimental. Keep shipping Rust. No reviewer was convened under the brief.

| Rung | Source files | Test files | Rust lines |
|---|---:|---:|---:|
| 0 | 0 | 2 | 1251 |
| 1 | 0 | 1 | 136 |
| 2 | 5 | 0 | 983 |
| 3 or 4 | 0 | 0 | 0 |
| All | 5 | 3 | 2370 |

The local delivery checker is complete. It matches Rust on panics and on
scripts over 4 GiB (see AUDIT-RESPONSE.md).
Four production files remain partial. The agent manifest test is replayed.
Both other test files have uncovered cases.

## Shared publication map

No rows advanced. All three requested rows import the lead's WebFile
map through the joined output module. K loads the flat input, allocates
the ordered rows and byte pool, edits the map and returns the stored
bytes. Rust converts at the boundaries. The debug or test adapters also
compare the new answer to earlier K interfaces. Only the new map is used
as the result. The exact remaining requests are in NOTES.md.

| Rust file | New K work | What still waits |
|---|---|---|
| output.rs | Merge file and asset paths, select the final fingerprint and return spans for writes | Live fingerprint cache, receipt and staging resources, host IO and conversion to the caller's outcome |
| delivery.rs | Replace both delivery files and splice the tag into each eligible HTML document | Typed DeliveryBootstrap decoding and field errors, URL checks, reads and incremental digest |
| agent_manifest.rs | Check file names before assets and insert the projected sidecar on success | Plan, Recording and Census transport through build_for |

The map has u32 lengths and offsets. Replacing or splicing an entry
retains the old bytes in the private pool. The current interface lacks
segmentation and separate allocation and decoding errors. See BLOCKERS.md
for the compiler friction, including a temporary scratch symlink collision
with the Rust converter. The converter was restored and the shared tree
verified clean. Subsequent builds use a distinct path import.

## Verification

This run uses Laser 3214567e49a7, Exact3 fa6a2bcc and rustc 1.100.1.
`./check.sh check` ran from a fresh clone under `env -i` with only the
shared k-port environment, `RUST_TREE`, `CARGO_TARGET_DIR` and
`LASER_CACHE_DIR`, and it exited 0. AUDIT-RESPONSE.md answers each audit
finding and holds the full stage table.

- 640 replay tests passed on optimized native, ASan/UBSan, Pilot and
  Wasm. They are 607 Rust vectors plus private tests. Native64 and wasm32
  each have 1,559 Lean approvals and 911 retained checks. The five-group
  join checked 75 sources with no diagnostics.
- The local checker matched Rust on 5,695 edge comparisons and 1,000,000
  generated scripts, whole and in parts, including 20,007 scripts where
  Rust panics. K signals each panic with the word count, and the adapter
  raises Rust's text. Scripts of 2^32-1, 2^32 and 2^32+12 bytes also
  agree. The native fuzz matched one million each of publication maps,
  signed delivery maps, sidecar maps, HTML edits and measurement batches,
  plus 100,000 inventory checks and the whole 59,218-byte module.
- Stubbing each of the 39 exports alone makes the smoke test fail, 39 of
  39. The integrated `local_delivery.rs` holds no Rust tokenizer.
- Mutations: `local_delivery` and `local_parts` were swept afresh with 80
  mutants each and the three map files with 40, all under 3214567e. The
  auditor's ten mutations all fail the replay. Every survivor has a
  reason in `mutation-survivors.tsv`. The other 13 files keep their
  three-mutant 335a4d45 result, because their text did not change.

| Cargo package | Passed | Failed | Ignored | Exit | Failures also failing on stock |
|---|---:|---:|---:|---:|---:|
| exact-static-web | 1,034 | 50 | 250 | 101 | 50 of 50 |
| exact-web-routes-check | 85 | 6 | 21 | 101 | 6 of 6 |

The check reruns the unmodified crate, on the same machine, on exactly
the tests that fail with K, and passes because no failure is K's. Four
web failures need an esbuild install that this machine lacks. Rung 3
needs both suites to exit 0, so no row claims it.

## Measurements and repository gate

These measurements predate the audit response and were not rerun.
Optimized signed attachment including the host conversion took 42.40
times Rust at the paired median, with 3,915,776 versus 3,014,656 bytes
median peak RSS. Integrated three-file publication took 0.91 times
Rust at the paired median. Second and eighth ratios were 0.66 and 1.83.
Median peak RSS was 14,073,856 bytes mixed and 15,810,560 stock. The
integrated binaries use the unoptimized Rust test profile and release K.
That comparison is unresolved. The attachment regression rules out
adoption. See research.md and the two baseline JSON files.

The repository gate exceeded its 60-second budget. All four components
passed separately, including 22 cap tests and 2,305 references across
337 LLP documents. See oracle/gate-map.txt.
