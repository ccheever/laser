# Grid sizing audit

Both assigned files reached native rung 3. The 1,015 source lines in
sizing.rs are complete. All 57 test lines in fractional_tracks.rs are
replayed. This is 1,072 lines by wc -l, with zero files at any other
highest rung. The original assignment counted two extra lines.

## Seven checks

1. Laser 378c10b8 and 2f0700f0 both passed the updated join with rustc 1.100.1. All sizing f32 literals have explicit types. The grid silent findings belong to geometry.
2. The check ran in a git archive on Linux x86-64 with unchanged sizing file hashes. macOS arm64 has a separate time measurement path and was unavailable here.
3. The archived native owner built and the layout join verified with RUST_TREE, LANE_ROOT and EXACT3_PIN unset.
4. The overlay replaces only sizing.rs at run time. Both the generated owner and the complete Rust adapter replayed all 64 reference traces.
5. The coverage rows use wc -l and mark the tests replayed. See the [requested pin](oracle/evidence-378c10b8.json) and [updated pin](evidence.json) for tool revisions and hashes.
6. The session passed 96 lifecycle rounds plus invalid span, count, exhaustion, refusal priority and retry tests. K checks bounds before narrowing.
7. On 378c10b8 across six files kmutate tried 240 faults. Tests initially rejected 227 and now reject nine more. The four equivalent changes are listed in [mutation-survivors.tsv](mutation-survivors.tsv).

## Results

The owner build has 377 Lean-approved sites and 152 residual checks.
The joined layout verification has 621 approved and 190 residual.
The three execution modes passed 81 tests covering eight original
width vectors, 64 axis traces with 3,885 steps and nine private tests.
All 57 seeded regressions failed their designated test. Bounded Wasm
passed the 64 traces in Node.

On both compiler pins the lead's staged checks passed 96 replay cases and 96
owner cycles. A supplemental 32-seed run matched 2,048 traces and
132,399 calls byte for byte. Its reproduction command is in research.md.

The unmodified grid suite passed 65 tests including ignored cases.
The default dependent block suite passed 181 with four ignored. Two
ignored tests ran separately on both trees. Cancellation passed.
Reuse failed identically on both. The million-line clamp and link-map
tests kept their default ignored status.

The eleven-pair benchmarks saw median K slowdowns of 61.38% on
378c10b8 and 35.21% on 2f0700f0. Rust controls varied substantially.
Peak RSS was 2,359,296 bytes for each sample. Keep shipping Rust. See [research.md](research.md)
for raw samples, comparisons, initial build errors and corrections.

The offline repository check passed 22 cap tests, issue formatting and
LLP validation. An earlier run during the initial port allowed npm's
notifier to request metadata despite the offline restriction. No
package was installed. Subsequent runs disabled the notifier.

## Remaining limits

The arena storage used by the native owner fails on wasm32 with `unknown type name 'LaserArena'`.
The Wasm test replaces arena storage with 32 rows per array. The native
owner uses u64 bits for a signed line loan because a signed slice in
an owner reports `unsupported owner slice or mode`. Joined sources
remain necessary for record calls. No native sizing row is blocked.

## Supplemental failure

```text
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
test bounded_runs_and_cancelled_restart ... ok
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The stock and overlay outputs first differ internally at the key for
node 5. Both have SpaceId(11) on the left and SpaceId(0) on the right.
Their matching output digest is in evidence.json. This is separate
from the enabled dependent suite. No independent review ran.
