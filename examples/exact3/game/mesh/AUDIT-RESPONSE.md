# Mesh audit response

## F3. Mesh and Easel

The reviewer’s Mac stopped while compiling the stock Metal dependency. On Linux the stock and overlay runs each passed 13 mesh tests and 71 Easel tests. The original suites reached 16 entries. The separate linear constructor test reached gmsh_linear. All 17 skipped entries caused their selected binary to fail. The seeded generator also checked a million model admissions and 512 rendered frames. All three rows retain rung 3.

The reviewer rejected M1 through M6. Projection adds a positive half before conversion to pixels, so the opposite-signed zero tie in the provider minimum cannot occur on that path. No model math or storage changed in this round.

## F2. Cargo failures

[The runner](oracle/check.py) now stops on an incomplete build with the stock or overlay phase, package, command, status and full Cargo output in scratch evidence. A simulated exact-gpu-metal build failure preserved the xcrun metal exit status 72 diagnostic for both packages and phases. [Parser regressions](oracle/results.py) cover missing and partial summaries, crashes, equal failure sets and changed test names with equal counts. A complete run compares the counts and the sorted failing test names qualified by target. Identical failures remain visible in the evidence.

## Per-entry controls and replay

[The current run](evidence.json) rejected all 17 entry skips and all 17 stock-answer substitutions. [The harness](oracle/answers.py) first requires a matching public result. It changes one return or edited buffer after a successful K call, then requires a visible difference. A second process calls the changed implementation and substitutes the unmodified Rust scenario result. The same test has to reject that substitution. Both processes must record the completed K entry and its change. Selection is per process in one instrumented build.

The [sweep manifest](oracle/sweeps.json) separates historical discovery inputs from the current ones. Each key covers the actual compiler pin and file hashes. The current native and Wasm checks use 3214567e. The earlier three-arm run on the same pin and inputs rejected all 58 fixed mutations. The full run checked the [receipt](oracle/fixed.json) and replayed the original vectors on all four engines. Snapshot 007 still matches byte for byte. The checker uses the newest published contents even if the snapshot label changes.

## Earlier reviews

### F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every provider in the join.

### AUDIT-2 F3

Updated the math copies, including shader_fns.lsrk and the complete generated definitions from game/math/shaders/definitions.lsrk. The check compares every vendored math file with its upstream source. The generated definitions travel with the K library.

### F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 17 actual injected skips failed their test binaries.

### F1 and AUDIT-2 F1

[The triangle fixture](oracle/scene.rs) has a unique first extreme and three different vertex colours. At 256 by 256 pixels with an orthographic height of 64, Rust gives a rectangle of [88, 108, 144, 208]. The channel product 55 × 79 × 217 gives 15. The fixed mutations skip the first index (P02/M02), read the final vertex colour (A1), and round with divisor 130051 (A2). All three failed the K replay. In a separate native injection each also failed the first generated frame. The 512-frame comparison checks draw batches, record words, payload updates, projected bounds, depth and tint through the renderer, in addition to the million admission checks.

### F4

First added a request for 268,435,456 vertices to the admission replay. The old byte limit failed it. K now receives a model-local slice of 16-byte vertex records and packs the output in bounded windows during registration. The adapter stores cumulative native-sized lengths. The K header tracks the low 32 bits for the renderer base vertex, matching the Rust cast. The replay straddles the former limit on one request and on append, also checks the maximum u32 count, and checks exact and short packing loans. The large counts are simulated without allocating four GiB. Individual models still use the Rust u32 vertex index domain. The separate u32 model, part and index table bounds remain explicit.

### AUDIT-2 F6

A stable merge sort interns canonical owner names. Indexed final changes, per-target priorities, per-owner release lists and a relocation table replace the nested scans. Normal processing takes O(K log K + P + B) for K keys with bounded key length, P parts and B pool bytes. Comparisons read common prefixes for variable-length keys. The injected single-pass fault can still insert into a sorted list. Tests cover duplicate keys, empty keys, transfers, compacted offsets, competing claims and scope mismatches. owner_stress_ns records three K transactions per size on 64 through 2,048 owners. These timings exclude the renderer.

The reviewed screen-depth expressions belong to unchanged renderer providers. They use a typed f32 constant and are outside the projection path used here. The current compiler includes the literal fix. The signed-zero tie in internal math was not observable in the reviewers' accepted views. The renderer comparison checks finite coordinates by bits.

### Verification

The native three-arm suite and Node Wasm run passed 55 comparisons across 5 groups. All 58 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected 157 of 164 changes. [Equivalence notes](mutation-survivors.tsv) cover six survivors. The owner and sync samples used a 90-second timeout after the [owner and sync run](oracle/kmutate-tint.tsv) and [second sync sample](oracle/kmutate-sync.tsv) exposed nine missing checks and one nonterminating mutation. All nine tests now reject their faults. The earlier discovery samples spanned a compiler change. Only the final run is counted. The remaining change, owners.lsrk line 16 with start <= n, timed out after both 600 and 90 seconds. When start reaches n the clamped end is n, so that mutant never advances.

| Sampled change | Mandatory replay |
| --- | --- |
| owners.lsrk line 18, remove the middle clamp | merge-tail sorts an unpaired final key |
| owners.lsrk line 24, read past the left run | merge-exhausted interleaves a, c with b, d |
| owners.lsrk line 42, drop the empty batch guard | empty-keys accepts no changes with zero scratch |
| sync.lsrk line 142, permit a conflicting late assignment | late-conflict checks the original claim and the refusal after bypassing preflight |
| sync.lsrk line 191, acknowledge binding with false | bound-result requires a true result and observes the subsequent payload update |
| sync.lsrk line 2, accept the first absent model | model-end checks model 1 with a one-model table |
| sync.lsrk line 94, reject a release without a claim | release-empty checks that a different owner keeps its claim |
| sync.lsrk line 122, index claims with no changes | sync-empty uses the adapter’s zero-length work loan |
| sync.lsrk line 146, insert an existing link again | repeat-link checks that a retained claim has no self-link |

The earlier release-pass mutation became harder to observe after indexing the owners. The replay now assigns two parts to one owner and then issues a single removal. Rust releases only the first matching part. The mutation incorrectly releases the other part on the assignment pass.

The first Wasm replay failed Lean verification in gmsh_one. Explicit reads of the twelve fixture slots replaced that test loop. The production library still accepts the larger vertex counts above.
