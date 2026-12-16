# Web output lane

Experimental. Keep shipping Rust. No reviewer was convened under the brief.

| Rung | Source files | Test files | Rust lines |
|---|---:|---:|---:|
| 0 | 0 | 2 | 1251 |
| 1 | 0 | 1 | 136 |
| 2 | 5 | 0 | 983 |
| 3 or 4 | 0 | 0 | 0 |
| All | 5 | 3 | 2370 |

The local delivery checker is complete for generated continuations at the pin.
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

Laser 3214567e49a7, Exact3 fa6a2bcc and rustc 1.100.1. Run ./check.sh
with the lane environment. The preceding evidence is in oracle/pre-map.
The current evidence includes the full run plus the stronger short-buffer
test, repeated on every arm and Wasm, and the repeated sidecar sweep.
The production K was byte-identical across those runs.

- All 272 Rust vectors and 28 private tests passed on optimized native,
  native ASan/UBSan, Pilot and Wasm. Native64 and wasm32 each have 1,378
  Lean approvals and 819 retained runtime checks. The five-group join
  checked 71 sources in four modules with no diagnostics.
- The native Rust differential matched one million publication maps,
  one million signed delivery maps and one million sidecar maps. The
  signed run includes the entire 59,218-byte module. The sidecar generator
  exercises the pinned ASCII fast path. The Cargo oracle includes Unicode.
  A million script checks, a million HTML edits, a million measurement
  batches and 100,000 inventory checks also matched. Some inputs overlap.
- All 38 default binding substitutions and 32 individual removals of
  required trace counts were caught. The three new files refused all
  nine seeded mutations after the added sidecar guard. The original
  sidecar sweep is in oracle/pre-map/first-sidecar-sweep.tsv. Fourteen
  unchanged files retain their earlier results at 335a4d45. The combined
  ledger has 49 refusals, two equivalent mutations and no unexplained
  survivors or timeouts.

| Cargo package | Passed | Failed | Ignored | Traced K calls | Exit |
|---|---:|---:|---:|---:|---:|
| exact-static-web | 1,038 | 46 | 250 | 430,719 | 101 |
| exact-web-routes-check | 85 | 6 | 21 | 11,789 | 101 |

The web total spans 88 targets including the doc test. All 455 enabled
library cases passed. Web called the new publisher 6,854 times, signed
delivery twice and the sidecar once. Routes called the publisher 112
times. The sidecar test had 104 traced calls. Five of six output tests
reached K. One stops at an upstream bake refusal. Delivery passed three,
failed once at a loopback bind and ignored two hourly browser cases.
One JavaScript mutation case reads the script directly.

Both suites still fail, so ./check.sh exits nonzero and rung 3 remains
blocked. All failing names occur in the archived stock controls. Forty-five
web diagnostics match after normalization. For seeded_text_geometry,
stock timed out in the Bun hook. The mixed run reached the loopback bind
and was denied. The six routes panic locations and next lines match.
See oracle/exact-static-web.txt, oracle/exact-web-routes-check.txt and
oracle/control-comparison.json. Run python3 -B oracle/compare_map.py
to compare these captured outputs. The other production blocker is
output_measure.rs, where Rust supplies scoped threads, a mutex and the
quality 11 window 22 brotlic stream.

## Measurements and repository gate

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
