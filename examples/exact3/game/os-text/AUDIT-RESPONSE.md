# OS text audit response

## N2 and platform limits

The reviewer confirmed the glyph range mapping with signed i64 indices. The K slice already has that type. No Apple implementation change was needed. The reviewer’s native samples covered up to 164 faces. Only the scripted host exercises a full 256-face table and a failed retain. This Linux run used the scripted framework for 1,001,000 comparisons apiece of shape, face and raster results. Both conditional test inputs ran through painter preparation. All seven Apple entries rejected both skip and stock-answer substitutions, and each original case rejected two skips. Real macOS font operations and Metal submission and readback remain untested here.

Chronobounce still fails chronobounce_renders_arena_pill_blur_and_exgl_glyphs_on_wgpu at render_end_to_end.rs line 184 on both sides because there is no suitable graphics adapter. All seven rows stay at rung 2.

## F2. Cargo failures

[The runner](oracle/check.py) now stops on an incomplete build with the stock or overlay phase, package, command, status and full Cargo output in scratch evidence. A simulated exact-gpu-metal build failure preserved the xcrun metal exit status 72 diagnostic for both packages and phases. [Parser regressions](oracle/results.py) cover missing and partial summaries, crashes, equal failure sets and changed test names with equal counts. A complete run compares the counts and the sorted failing test names qualified by target. Identical failures remain visible in the evidence.

## Per-entry controls and replay

[The current run](evidence.json) rejected all 18 entry skips and all 18 stock-answer substitutions. [The harness](oracle/answers.py) first requires a matching public result. It changes one return or edited buffer after a successful K call, then requires a visible difference. A second process calls the changed implementation and substitutes the unmodified Rust scenario result. The same test has to reject that substitution. Both processes must record the completed K entry and its change. Selection is per process in one instrumented build.

The [sweep manifest](oracle/sweeps.json) separates historical discovery inputs from the current ones. Each key covers the actual compiler pin and file hashes. The current native and Wasm checks use 3214567e. The fast Wasm stage rejected all 59 fixed mutations. The full run checked the [receipt](oracle/fixed.json) and replayed the original vectors on all four engines. Snapshot 007 still matches byte for byte. The checker uses the newest published contents even if the snapshot label changes.

## Earlier reviews

### F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every provider in the join.

### F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 18 actual injected skips failed their test binaries.

### AUDIT-2 F5

The fifth banner in got_banner starts with an empty line followed by a line containing A, an embedded line break and a lightning bolt. The original source bytes, line origins and glyph spans come from Rust. Testing accumulated bytes in place of the line number (M15) drops the separator and now fails replay. The platform-specific Apple implementation and tests require an Apple host. Chronobounce could not acquire a graphics adapter in either run.

### Verification

The native three-arm suite and Node Wasm run passed 328 comparisons across 9 groups. All 59 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected 190 of 200 changes. [Equivalence notes](mutation-survivors.tsv) cover the survivors.

The separate Apple run on 3214567e reached all seven native K entries and rejected seven skipped calls. Both Apple test inputs independently rejected skipped shaping and rasterization. The scripted framework comparison covers host requests and results through the final rasterizer call. It cannot verify system font selection, real drawing or Metal pixels. The [Apple sweep](oracle/kmutate-apple.tsv) rejected 38 of 40 changes. The two equivalent changes are listed with the earlier survivors.
