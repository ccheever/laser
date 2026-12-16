# Ledger audit response

The independent review of 9103dc16d5 confirmed main.rs and shape.rs
at rung 2. I merged the integration branch, reproduced the two LSR0102
failures and kept all six coverage rows at their audited status. The
group's [evidence](evidence.json) records the current compiler pin,
compiler digest, platform, Rust version, commands and results.

## F1. Replay dependencies

The isolated replay was missing the definitions of LC_CAPTURES_SAMPLE
and LC_CAPTURES_ROTATIONS. [The input list](oracle/inputs.py) now joins
captures/paths.lsrk before captures/captures.lsrk. The default check
compares fresh Rust observations to the committed compressed vectors,
runs native O3, ASan/UBSan and Pilot, then builds and runs Wasm.
The standalone replay loads the Rust command source only when recording
or comparing with Rust. Run `./check.sh replay` without RUST_TREE to
test the checked-in inputs alone.

## F2a. Connected dependencies

The captures transfer code imports lc_message_box. The connected build
now includes [the shared message owner](../shared/messages.lsrk) once,
using the lead's join so arena parameters stay internal on Wasm.
[The integration test](oracle/integration.py) compiles both targets,
compares the two locked offline Cargo suites against stock by test name
and diagnostic, and checks five read-only command lines. It also
substitutes four results at the generated interface. A passing group
gate still requires the known fixture difference to agree with stock.
The fixture has not been refreshed.

## F2b. Mutation provenance

Regenerated the ledger_batch, witness_context and representative_rows
samples with the merged shared and vendor inputs. The changed shape
module has its own sample using the same Rust observations as the full
replay. [The sweep driver](oracle/sweep.sh) uses two workers, seed 1,
40 faults per module and a focused first stage. [The verifier](oracle/provenance.py)
checks the pin, joined inputs, vendor bytes, module dependencies,
tests, scripts and sample bytes. It records the original platform and
binary digest and verifies the binary on that platform. A different
platform must still match the compiler pin and every portable input.
The previous two-fault samples remain historical. They do not enter
the current totals.

## F3. Signed zero delta and element-specific natural size

[The recorder](oracle/vectors.rs) calls the original Rust key writer on
a default block, an image, both Svg variants and EmptyImage. All have
equal expected and actual widths. The first key is `block[]/0:width+0`.
Only the image has `@natural=37x51`. The two SVG cases use the same
positive dimensions as the image or no dimensions. Replay checks all
three key modes. The native comparison also passes these inputs through
the adapter. The named mutations `zero_delta` and `natural_image`
reproduce A and I in the review.

## F4. Packed tree validation

[The packed-input tests](oracle/shape_checks.lsrk) accept depth one
immediately after the root and reject depth two with status -2. They
also cover sibling separators, invalid root depth, a second root,
partial rows, property bounds, mode limits and short destinations.
The named mutation `jump_depth` reproduces L.

## Additional checks

A large node label exposed a real adapter panic. Rust prints the
Difference node even when it is larger than the packed document.
After recording the boundary vectors, the old adapter panicked with
`TryFromIntError(PosOverflow)` at 2^32. The K suffix now formats a u64
as unsigned decimal. The packed tree indices remain u32. Replay and
native compare 2^32−1, 2^32 and 2^64−1. The `unsigned_node` mutation
checks the signedness. The recorder also checks 17px and 17% widths.
The `percent_width` mutation incorrectly enables calc formatting.
The original 392 observations remain a byte-identical prefix.

The shared base files are outside this group's write scope. The
content check confirmed every copy, including number, pull and radix,
against the newest snapshot. No private copy or vendor edit was needed.
The check also regenerates the Debug escape transitions using the pinned
toolchain and compares the committed constant byte for byte.

## Audit checkpoint

The repaired check replayed 402 Rust observations and passed 536
tests on each of the four backends. All 65 named faults were caught.
A, I and L failed 12, 3 and 1 assertions respectively. The wider
sample also found one change on the declaration line that needed a
separate test. The line contains both a calc argument and a failure
return. The percentage vector checks calc. A malformed property span
is needed for the return. I tested that additional case separately
before updating the module tests for the follow-up check.

Both connected builds succeeded. Stock and adapter agreed on 304
passes, one paragraph failure and 130 ignored in corpus. Parity
agreed on 161 passes and 39 ignored. Five command comparisons and
four real-binary substitutions passed. The separate harness rejected
all 33 adapter bypasses and the 11 offline Rust tests passed.

## Follow-up on the partial ledger row

The new test `test_lc_shape_bad_declaration` first renders a valid
percentage and then moves its extra-byte offset beyond the input.
This catches the dropped failure return. The shape sample now catches
all 40 faults. The default check also names each of the two changes
on that line independently as `decl_refusal` and `percent_width`.

K now publishes an ordered list of matches from the stored flags.
The live list already came from lc_ledger_finish. Rust no longer
builds tree sets in the live comparison. Both floor checks borrow
the prefixes K returned. The original Rust test can still supply
its sets through a private forwarding function. The new tests cover
invalid set and corpus IDs, capacity, the first and last seeds,
an empty result and a nonbinary flag. The Rust comparison checks
the order against the original set iterator. The named mutation
`matched_list` drops the offset, and the adapter check substitutes
the Rust answer for `members`. The connected suite must actually
visit lc_ledger_members.

The clean checkout passed 538 tests on each backend and caught all
67 named faults. The added malformed declaration check also depends
on the zero delta. A, I and L now fail 13, 3 and 1 assertions.
The declaration refusal and member offset changes fail one each.
The four samples caught 158 of 160 mutations. The two remaining
changes have individual explanations in [the table](mutation-survivors.tsv).
All 26 vendored base files matched snapshot 007.

The clean run repeated the Cargo and CLI results and rejected all
34 adapter bypasses. The corpus trace contains 64 K functions including
lc_ledger_members. The [handoff](REPORT.md) records the remaining
browser and fixture failures and the exact coverage limits.
