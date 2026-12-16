# Apple tool Swift link experiment

**Type:** Research
**Status:** Experimental, blocked on integration
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

The two production modules and three test modules in coverage.csv use the
lead's frozen layout. See LLP 0041#parallel-handoff, LLP 0041.004#conversions
and LLP 0037#what-remains-expensive. No new language feature proposed.
The lane brief excludes independent review. Astra 6.3, Fable and Neon
seats are open.

Before measuring, use the full entitlement truth table as a selection
microbenchmark, then source prefix mappings as the path workload. Measure
alternating optimized batches in one process with identical borrowed
inputs, check outputs and retain elapsed nanoseconds, a repeated Rust
control and process peak RSS. Compare paired median K/Rust time with a
95% bootstrap interval. Require its upper bound below one and integrated
confirmation before adoption. A tie, missing workload or different memory
ownership leaves shipping Rust in place. Exclude filesystem and derq
from the predicate measurement. Their costs need an integrated run.

## Entitlement request

[observed] The first isolated run at 3321fcd11c measured 21 paired
batches of 800,000 predicates. K/Rust median 1.295 (1.288 to 1.466),
repeat Rust/Rust 1.000. Combined maximum RSS 2,506,752 bytes. Neither
predicate allocates. Rust can inline its branch, K pays a checked FFI
call. This measures a different boundary from a joined K caller.
[inferred] Keep the check inside the K link job when measuring end to
end. No evidence that spelling the Boolean expression differently
would help. No compiler change requested.

## Path owners

[observed] The native and Wasm jobs join snapshot 007 for UTF-8, radix,
typed JSON events, unknown-field skips and string escaping. The ordering
writer lends its private append, error quoting and publish functions.
catalogue_inputs supplies the target. The oracle creates a temporary
private catalogue handoff solely to exercise archive paths, never for
a real product. Rust's own tests and stock bodies stay in the reference
tree. Scratch adds a test-only caller to reach private items.

[observed] First path run failed test_link_fold_22 (87 passed, 1 failed).
The second array element is reported at column 9. Corrected the K offset
and kept the case. The first sweep accepted a failed append, a removed
page 1 request and the wrong list EOF message. Added a bounded arena,
six request checks, and a truncated list. The first Rust overlay failed
E0716 at paths.rs:46 on a temporary array slice. Iterating by value
lifetime through the loop fixed compilation.

[observed] The first matched output experiment (initial-baseline.json) used
10,000 mappings per batch. K plus conversion back to 14 owned strings
took 1.412 times optimized Rust (1.261 to 1.784). Combined RSS was
2,981,888 bytes. Rust builds its final strings directly. K adds a
private arena and copies its prefix into 512 bytes of borrowed storage.
[inferred] A joined consumer can read spans without decoding owned
strings at every append. Test that separately in the integrated pass.
No language change indicated.

## Host selection

[observed] 148 native and Wasm tests passed. The real provider
response between the material and refresh stages is an explicit loan.
The linked overlay passed the Rust vector producer. Its first two
builds failed with E0425 for OptInHosts and E0308 for literal_value.
Slice the original declaration before replacing the function, and
borrow the iterated binding. The minimum version projection copies
only ast_version, ast_part and ast_minimum from the unmodified stamp
vendor. The whole file also needs unrelated plan and font functions.
Keep it byte-identical and verify the projection. K uses the ordering
writer's existing debug escaping. Plan, package and motion calls stay
with their respective owners. This workload adds two unbounded private
append buffers on the blur and deployment paths. No timing conclusion
from the isolated predicate extends to those calls.

## Link and executable checks

[observed] The differential runs 146 crate cases, 167 private Rust
block cases and 17 K checks. Three guard plans feed the Swift defines,
including both sides of the unguarded control. The flags and archive
cases project values into the original decision blocks. The symbol
probe runs the original image root query and refusal block, including
all enabled, disabled, repeated and co-occurring roots. The reduced
Rust structures stand in for the caller. No catalogue is built by
these probes. The wider comparison runs one million ASCII version
cases through a finite SDK JSON grammar against Rust integer parsing.
This last run is optimized native only. It establishes nothing about
arbitrary malformed JSON.

[observed] Three flag probes failed in the first 320-case run. A
substitution during authoring also changed the literal apple-vectors,
making a 13-byte suffix guard too short. Pilot reported a bounds trap
on a 33-byte comparison, and both native builds failed the same cases.
Restoring the literal fixed the suite. The first dispatcher build
returned E0308 at @run because run_swift also returns stdout. Discard
stdout on success, propagate failure. A separate reader holds the
symbol text. More probes refused initial mutation survivors on minimum
version parsing, invalid host stages, refresh rejection, allocation
failure for resident flags and the completion word count.

[inferred] Command spans and issued-end checks let K keep one pending
operation per job. A direct K consumer would avoid rebuilding the flags
at the Rust boundary. The current adapter retains Vec storage, source
partitioning, provider calls, file reads and writes, marker construction,
plist overlays and cleanup. Swift and core do not yet have landed
group sources in this checkout. The selection predicates, package graph,
motion effects, origin, catalogue reads and publication remain outside
the measured K jobs. A separate integrated profiling pass needs working
product builds. Keep Rust. No language revision or sub-RFC proposed.

## Verification workload

Before timing the final build, add the successful no-root scan and
a late keyboard rejection to the two existing workloads. Each sample
consumes 250 identical symbol tables with all switches disabled, 128
ordinary records followed by the optional forbidden root. Compare the
Result including owned error text to the Rust block used in sections.py.
Use the same 21-pair rule, paired controls and combined RSS. The isolated
predicate is an inline expression, not an end-to-end product build.
The initial path and second isolated predicate readings remain in
initial-baseline.json. The first predicate run is in commit 3321fcd11c.

[observed] At the staged job checkpoint (03483da852), baseline.json
records these results. Each interval resamples 21 pairs 5,000 times
with seed 42. Combined peak RSS was 2,998,272 bytes. No per-arm resident
memory or device footprint was measured.

| Workload | K/Rust median | 95% interval | Repeat Rust/Rust |
| --- | ---: | ---: | ---: |
| No forbidden symbol | 17.610 | 16.625 to 23.171 | 1.000 |
| Keyboard rejected late | 21.522 | 17.853 to 25.164 | 0.997 |
| Source mappings | 1.379 | 1.334 to 1.546 | 1.054 |
| Entitlement | 1.267 | 1.151 to 1.275 | 0.993 |

[inferred] K validates UTF-8 and calls base_find for successive roots.
The optimized Rust block receives a str and uses contains. Test a
single-pass candidate filter and a validated text loan during the
integrated profiling pass, with the same rejection order and negative
controls. The relative cost of scanning, validation and the ABI is
unknown. These pairs do not establish parity for any workload. Keep
shipping Rust. The later read protocol and diagnostic fixes touch
none of the four measured functions.

## SDK reads and error display

[observed] The overlay's fixture loop used to choose how many paths to
read and when to stop. The three-word K job now issues the next path
and accepts exactly one completion per read. Tests cover a short path
destination, a repeated issue, a stale completion, aborts at every
position and an attempted retry after failure. Caller-owned file data
lives through the last decode only. WORKAROUNDS 17 and 37 describe the
host and slice constraints. Plain record imports do not address the
private writer and visitor dependencies in this join.

[observed] The first focused SDK run passed 13 of 16 probes. The visitor
reported a map and a sequence one byte too late. Use the opener's start
offset for both, including a truncated map. Reread only malformed
ignored fields through the typed visitor for their original diagnostic.
The additional floating-point cases use num's integer digit generator,
nearest-even rounding, signed zero and the JSON exponent cutoffs. K
refused the local name out with LSR0002. Renaming it printed allowed
the combined check. All 33 focused cases passed on three arms. The
vendored decimal, digits, records, text and writer files are unchanged
from examples/exact3/num. The combined join reuses selection's decimal
implementation and Canvas's remaining declarations. No Rust formatter
or generated lookup table participates.

[observed] The first read-protocol sweep accepted fixture prefix append
failure, an incomplete completion-state check and a removed malformed
Version error. The next one found a forced success during float error
publication. Added bounded arenas, stale and malformed job cases, a
missing value, and a value truncated at EOF. The final check uses a
31-byte arena, which fits the prefix and just one digit. Check partial
internal work and reject publication. A separate explicit mutation
reverses BACK_GUARDS for all three captured plans. It checks the define
emitter only. Rust still supplies the plan flags.

## Device cases

[observed] The explicit ignored core tests do exercise production K.
The ordinary five product_paths tests only exercise local Rust helpers.
The initial classification of the entire product file as untouched
changed when the linked device tests completed. Hello and Notes each
built two actual arm64 release bundles, using the current engine and
the incremental core. Only these two tests bypass the missing hourly
checkout harness. A successful Notes assertion does not prove checkout
independence. Credit rung 1 for this test file's subset. It lacks a
three-arm differential of the products themselves.

| Product | Engine bytes | Core bytes | Linked assertion |
| --- | ---: | ---: | --- |
| Hello | 4,996,264 | 1,650,696 | Fails at product_paths.rs:654 on the engine's routing contribution |
| Notes | 5,592,096 | 4,313,848 | Passes the copied-engine exclusion |

These are stripped executable lengths, not RSS. The Hello core is below
the two-million-byte bound, but the engine control failed first. The
elided symbol ledger must still be checked. Do not infer passing C8.

## Integration caveats

[observed] An earlier concurrent stock run reported a collision between
two copies of exact-canvas in resident.rs:474. Its macOS doctest also
reported E0463 for exact_apple_tool after 128 ordinary tests had passed.
Serializing the target to one scratch checkout gave a clean macOS run
including doctests. The linked tool passed 423 with 43 ignored and the
PID 1 case excluded. The stock retry isolated the same Swift ceiling
failure at ratchets_tests.rs:119. No shared source was edited to move
a measured ceiling. In the active shell the compiler binary itself
reports 3214567e49a7. The compiler bulletin header names dc92ac9b.
Use the executed version in evidence.json. The driver checks every
entry, the exact name set, native arms and Pilot fuel.

## Follow-up checks

[observed] The final integrated run captured 178 crate vectors against
the original and the linked harness, 167 projected Rust block cases and
20 private tests on three arms and Wasm. Its 34/35 sampled result
is preserved at efc30264e6 and under integrated_run in evidence.json.
The last short-buffer test raised private coverage to 21 and refused
the remaining mutation. The separate ./check.sh differential rerun
passed all 366 checks per arm and on Wasm, with 35/35 faults refused.
The compiled source hash, pins, vectors and Lean report agree across
both runs. No production change separated them.

[observed] ./check.sh probe swapped the K library under unchanged ABI
bindings, Rust callers and generated Swift constants. All 178 ordinary
answers matched first. Eight substituted output spellings affected
exactly 48 vectors, all as predicted. See probe.json. This verifies
runtime calls for those outputs. The marker experiment cannot establish
ownership of data assembled in the Rust compatibility layer.

[observed] The 511-source graph verifies with all 15 landed groups in
order. The lead's 274-file inventory agrees on file lengths and shared
layout. The exact-macos dependent passed 128 tests and ignored 77 over
14 suites. Its doc suite contains zero tests. Of 468 library tests,
423 passed, one failed, 43 were ignored and one was excluded by the
lead. The simulator guard build separately failed before linking on
the catalogue stamp. The two checkout tests separately failed at
git rev-parse HEAD. There is no proof of independent-checkout parity.

[observed] ./check.sh products repeated both tests after restoring
the Rust files and checking their bytes. The two Hello and two Notes
bundles matched on all 16 file hashes, bundle sizes and executable
sizes, including both copies of each engine's plan. Stock repeated
the routing failure at the same line and passed Notes. The command
exits nonzero on that assertion. products.json records both outcomes.
This comparison uses one scratch checkout and reuses build caches.
Neither the test durations nor the four file matches establish timing
parity. No adoption.

## Update 7 follow-up on Swift link

[observed] Before changing the adapter I reran the entire check at
3214567e49a7. See steer-baseline.json. The baseline failed the stock
gates with 366 passing replays per arm. It contained 35 refused faults,
1,455 approved Lean sites and 768 residual checks.

K now owns component walks over raw path bytes, a stable source
partition, the post-attachment TransportHost observation and the
Ibex exclusion. The same record declarations serve the private
byte ranges of the argument, component and metadata jobs. Sorted
usage keys merge with right-hand replacement. An open-addressed table
keeps the first occurrence of each new URL in encounter order. K
selects the style and controls predicates as named operations.
K writes the payload span and destination for each literal argument,
the include bytes, the missing archive diagnostic and the site name.
The ABI returns indices into the original provider rows. Provider
objects and strings still outlive the K calls.

[observed] The new tests compared a million inputs per native workload.
The source and symbol probes run extracted Rust decision blocks. The
metadata and command checks use BTreeMap and path references. They
are independent algorithm checks, not full Rust build replays. The
three new executable K files refused 36 of 36 faults. rows.lsrk has
only declarations. Its contents participate in both consumer hashes.
An earlier command mutation survived because the suffix was always
nonempty. Changing the publication step to check actual destination
capacity and exercising an exact fit removed the insensitive branch.

[observed] The full comparison now checks stock failures with the same
suite filters, including all nonexcluded library tests. Its acceptance
does not certify a working shipping build. The adapter check compiles
all original Rust alternatives together and selects one per process.
Fifteen substitutions produced the same answers and all fifteen missed
the required K return. This does not prove every internal value is
consumed. Installed body hashes also reject unreviewed substitutions.
Eight output changes in a separately linked K library changed 53 of
178 responses exactly as predicted. Generated constants were held fixed.

## Language notes

The callback form works for these two closed binding predicates.
A four-input operation needs named arguments at the type and call.
A borrowed byte slice cannot be stored in a shared record. Offsets into
an immutable loan make the end of the loan explicit, but need a separate
owner when provider calls can append or replace command buffers. No
syntax change is needed for the numeric rows. No provider or lifetime
guarantee is assumed across the ABI. Retain Rust pending integrated
measurements and an independent comparison.

## Update 7 follow-up on paths

[observed] Replaying unmodified paths.rs functions with deterministic
file and catalogue responses exposed six wrong error positions in the
first 4,096 SDK cases. The ignored-string reader stops *before* the
bad control byte. The borrowed-string reader consumes it. Moving the
offset back only in the ignored-field path removed those differences.

Case 164343 then exposed an extra token after a sequence value.
A one-field struct visitor stops after its borrowed string. It checks
the end of the sequence without parsing a second value. K now preserves
the first extra byte position and distinguishes trailing commas.
A byte substitution in an ignored array also exposed serde's separate
"expected value" diagnostic. The generator includes all byte values at
all offsets of four short documents, nested arrays, escaped and raw
keys, truncation, invalid UTF-8, control bytes and multi-line inputs.
The surrounding input and fixtures include 65,535-byte boundaries.
This is not a proof for all serde errors or the u32 length boundary.
There are no float parameters. Numeric JSON tokens include -0.0,
overflow of either sign, a subnormal and the invalid spellings NaN
and Infinity. Public observations are diagnostic and path bytes.

[observed] The five native path comparisons each completed 1,000,000
cases. The oracle includes the source from paths.rs up to the build
entry and the original catalogue target. Root and reads are controlled
inputs. The path flags are compared per argument, including embedded
NULs and lossy display of non-UTF-8 native paths. Testing file bodies
in short UTF-8 chunks forces boundaries even on small strings. The
Rust ABI loop releases one read before requesting the next, and K
chooses all JSON punctuation. The checked SDK visitor still borrows
one contiguous slice. Files beyond the ABI size and the live seed
product lifecycle are unverified. No new language proposal.

[observed] On the earlier SDK edit two mutants had no observable input
at their changed boundary. The subsequent delimiter fix changed the
tested slice. Its sweep rejected 11 of 12 for sdk.lsrk and 12 of 12
for paths.lsrk. Publishing a zero-length path or diagnostic is impossible
after emitting the mandatory literal. mutation-survivors.tsv records the
old and current reasons keyed by digest. Only the current one applies.
The check rejects an unexplained survivor or changed digest.

### Updated measurements

[observed] The same optimized Rust controls and K calls ran in
alternating batches. The source_paths arm now converts the 14 offsets
returned by K into owned strings. The fixture fits in the first output
buffer. See baseline.json for all 21 measured pairs per workload. The
intervals are paired median bootstrap intervals with 5,000 resamples.

| Workload | K / Rust | 95% interval | Rust repeat / Rust |
| --- | ---: | ---: | ---: |
| Entitlement decision | 1.282 | 1.278–1.291 | 1.001 |
| Source paths | 1.244 | 1.231–1.256 | 1.003 |
| Clean symbol scan | 18.221 | 17.760–19.661 | 0.999 |
| Late keyboard refusal | 18.845 | 17.757–19.227 | 1.000 |

Combined peak RSS was 3,211,264 bytes. The benchmark does not isolate
the per-language peak or the cost of the surrounding provider calls.
The fixed work excludes OS calls. The shipping Rust build was compared
for correctness only. No integrated performance win is established.
Retain Rust and profile full builds separately before adoption.

## Provider follow-up

[observed] The merge at 6af607bf61 supplied Swift, capture and core.
The combined library now contains 669 source files in 31 groups.
The supplemental test runner uses the lead's build and ABI with
the original swift_link_tests.rs unchanged. Each composite emission
compares the full Swift bytes on the original video and switch inputs.
A captured-input probe compares the presence bit and the clock and
shown authorities. The core probe runs each own variant with and without
observation plus the ordinary link. It checks mark paths, both framework
toggles and plist publication. The scene catalogue probe covers all
32 combinations. All 11 tests passed. These providers changed the
remaining Swift test blocker to direct core-link admission. They do not
supply one shared mutable command owner. The package, archive, Swift and
publication boundaries remain in the main compatibility driver.
