# OS text audit response

The references below use the later report first. The earlier review is named AUDIT-2. The [full run](evidence.json) records the actual compiler and Rust toolchain, inputs, command exits and Lean totals. Both pure K targets were also checked from a Git archive with the Rust tree variables unset. The test checkout remained byte-identical.

## F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every provider in the join.

## F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 18 actual injected skips failed their test binaries.

## AUDIT-2 F5

The fifth banner in got_banner starts with an empty line followed by a line containing A, an embedded line break and a lightning bolt. The original source bytes, line origins and glyph spans come from Rust. Testing accumulated bytes in place of the line number (M15) drops the separator and now fails replay. The platform-specific Apple implementation and tests require an Apple host. Chronobounce could not acquire a graphics adapter in either run.

## Verification

The native three-arm suite and Node Wasm run passed 328 comparisons across 9 groups. All 59 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected 190 of 200 changes. [Equivalence notes](mutation-survivors.tsv) cover the survivors.

The separate Apple run on 3214567e reached all seven native K entries and rejected seven skipped calls. Both Apple test inputs independently rejected skipped shaping and rasterization. The scripted framework comparison covers host requests and results through the final rasterizer call. It cannot verify system font selection, real drawing or Metal pixels. The [Apple sweep](oracle/kmutate-apple.tsv) rejected 38 of 40 changes. The two equivalent changes are listed with the earlier survivors.
