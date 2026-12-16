# Admission experiment

## Workloads and outcomes

The release decoder processed the same one million Format 7 bodies as the original Rust crate. 414,045 were accepted. Inputs include two literal load sequences harvested from regions.rs, wrong lengths, bad return bytes, nonmatching opcodes and all four operand bytes. An optional u32 needs a separate presence bit. Zero is a valid operand. K borrows the byte slice and allocates nothing.

The first seven alternating pairs in baseline.initial.json gave a median 20,294,208 ns for Rust and 7,544,625 ns for K. The ranges were 1,789,292 to 89,774,333 ns and 2,110,792 to 88,974,625 ns respectively. Minimum process peak RSS was 1,622,016 bytes for each arm on this Mac. The peak includes harness memory. Inputs and checksums agree. This shared host has wide timing variation. These samples support no speed claim for a full admission scan.

The final seven-pair run in baseline.json gave medians of 2,803,791 ns in Rust and 3,215,166 ns in K per million calls. Peak RSS across these runs reached 1,638,400 and 1,622,016 bytes respectively. The timing order reversed between the initial and final samples. Both runs used the same decoder and produced identical checksums.

The private selection module ran with recording providers under exact_tier2_text. All 256 presence combinations were tested without a failure and with four failure positions. K dispatches adoption or construction, shaper, grid, math, optional measurement and typography. Rust moves the box, performs the requested provider effects and carries the error. All 1,280 traces agreed. A zero-valued key is present. The opcode provider must see only the suffix and only after K has checked both prefix and exemption.

The public key predicates were checked on a million generated UTF-8 inputs. The lookup experiment used the pinned target_lookup body with controllable provider replies. A million generated calls and 6,400 retained traces check provider order and metadata overrides. The route loop used the original fragment with one route and a real Admission. One million generated path strings included empty segments, colons, non-ASCII names and embedded NULs.

Instruction counts share a preflight step. Bounds and overflow refuse the pair before either entry changes. The send harness used the original decision block with supplied source and mutation facts. The six kinds each have 4,096 combinations of range, arity, type, scheduling and link conditions. All 24,576 matched. Direct K tests cover the command, binding and paired-counter boundaries.

The refusal harness drives the exact adapter body and compares the entire Result with require_supported. Its 2,048 key sets and six selections cover zero counts, every list repair, simultaneous repairs, unrelated keys and buffer growth. All 12,288 results matched. The core provider still owns the Debug representation of the missing map. Admission validates spans, folds advice and requests the ordered suffix from lists/advice.lsrk. The first test expected a 59-byte repair. Checking the actual UTF-8 bytes corrected the test to 60.

## State and dependencies

The standalone graph reads the lists advice file from its owning group. The joined graph supplies it earlier in group order. vendor/core/admission.lsrk is the unchanged core/geometry/admission.lsrk. vendor/core/types.lsrk is its original status source. status.lsrk selects the four required constants locally. The borrowed core book uses a sorted array of triples containing the span, used count and missing count. The group implements the ordered support pass, its duplicate-layout exception and late findings. The Rust bridge owns vector capacity and the final map conversion. It keeps unpublished storage local and drops it on retirement. The bridge can still panic on allocation failure or an unexpected ABI status. It cannot yet retain a K count holder across boots.

The two direct debug layout tests bypass admission entirely. A separate Rust layout probe invokes vendor/core-layout/leaf.lsrk unchanged for measured-leaf and final-height decisions. Its two tests made 1,472 and 110 provider calls. CoreSession, the layout job, rollback and counters remain Rust. Only the first container test constructs a plan. All three original tests also run in the package comparison.

## Limits of the evidence

The observer captures 223 fixed plans, one container plan and 103 census plans with their admission projections. It compares 86,280 body decodes with the original rlib, session demand under three opcode policies, failure keys, property words and root-font use. The observer uses instrumented copies. A separate run keeps every Rust test file byte-identical to the pin. The census independently parses the encoded directory and VM stream for each plan before comparing the text ledger. The pinned ledger fails on line one even on stock Rust. No candidate was installed.

The portable suite contains 104 test entries. The larger native random streams and the full fixture observer do not run inside Pilot. The standalone export probe detects default returns on all 42 exports, including providers. This is a wiring check. It gives no coverage for untouched Rust bodies. The combined graph was checked with 13 groups. The admission library alone was verified and built with Lean.

Across eleven authored fragments the mutation sweeps sampled 219 changes. A surviving strict bound exposed the empty key at the end of the pool. The test now exercises that exact span. Two equivalent changes to repair dispatch exposed redundant conditionals. Removing those conditionals left all final samples refused. Larger fragments use sampled campaigns, so faults outside those samples remain possible. See BLOCKERS.md for compiler diagnostics, Rust const evaluation and missing providers.
