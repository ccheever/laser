# Paint audit response

The five assigned files remain complete at rung 2. The independent
macOS arm64 rerun at 49a000de2 confirmed the previous eight fixes
and the stock census failure. This follow-up uses K 9d7587d8 and Rust
fa6a2bcc with rustc 1.100.1 on Linux x86-64. The two new findings
concerned tests. The reviewer found no different answers in the port.

## G1. Skipping one caller of a shared K export

I reproduced Q1c in a scratch copy. Replacing the scalar clear call in
region_value with Rust's literal::clears passed the old probe. Three
other callers still exercised the same K entry.

oracle/private.rs now compares two guarded margin-left alternatives
in the real stock and adapted crates. The fixture parser produces the
same Clear declaration for both. With no baked link, “unset” passes
region_value and “clear” fails. The baked table stores a clear only for
“clear”. This exercises both the admission and collection decisions.

oracle/bypass.py adds track_caller to the test bindings and records the
location after each successful K return. The expected callers of shared
entries are declared independently. The normal probe requires all 57
exports at 64 distinct sites. In addition to 57 whole-export skips, the
probe individually skips four scalar clear calls, four lifetime calls
and two registration calls. Each process must abort or produce output
different from stock. No trace code enters the production K library.

The new probe refused Q1c with only scalar_clear, needs_table and
collect reached. A second fault retained the K call and discarded its
answer in region_value. The isolated skip caught the unchanged output.
The original whole-export probes still cover Q1a and Q1b.

## G2. Placeholder choices and replay boundaries

I reproduced A13 passing the old replay. The new
test_cp_paint_placeholder_choices binds numeric keys 1 and 2. Identical
red/black pairs share choice 0. Changing just the second dark colour
to green produces two choices with indices 0 and 1. The test also
compares matching and differing animation exit flags. The faulty
comparison failed this test in all three native arms. In the Rust
probe, a regional placeholder plan returns Some(0), Some(1) and None
for black, green and a missing key respectively. With A13 the probe
failed because green returned Some(0) instead of Some(1).

The replay now checks A3 at a 7% pivot in a 41-unit box. Changing
multiplication order shifts the binary32 result by one unit in the
last place. It checks A10 at the largest finite extent with the three
adjacent binary32 percentages around 100%. The relative and absolute
paths and both sides of the cap are exercised directly.

### A8 and A9

A8 has an exception to the reported equivalence. In a native scratch
build I exposed cp_paint_anim_entry to a Rust driver with a zeroed
u32::MAX-byte slice and a zero-length name. At start u32::MAX minus
19, the four-byte name length leaves 15 property bytes. The original
returned Ok(0). Changing the guard to accept 15 bytes gave
Err(OverflowTrap) when adding 16 to the property offset. Both
versions returned Ok(0) with 14 and 16 bytes remaining and accepted
a complete 21-byte tail. Only the mutation trapped.

motion.lsrk now factors this checked addition into cp_paint_easing_start.
The replay tests 15, 16 and 17 remaining bytes, an invalid starting
offset, and 15 and 16 bytes at the maximum slice length. This avoids
a multi-gigabyte allocation in the permanent regression.

A9 is equivalent. The adjacent binary32 values 1065353224 and
1065353225 bracket the positive press threshold and both are already
in the Rust vectors. See mutation-survivors.tsv for the arithmetic.
The other twelve edits from A1 through A13 are named regressions in
oracle/check.py, including the A8 change on the extracted guard.

## Previous audit

## F1. Clean builds and the Apple linker

The release oracle now sets CARGO_PROFILE_RELEASE_LTO=false before
invoking Cargo. Direct rustc links consume native objects and discover
dependencies from Cargo's JSON artifact stream. On macOS an explicit
SDKROOT wins. Otherwise xcrun locates the SDK, preferring an installed
26.x sibling. Vector parsing checks arity before zip for Python 3.9.
The Linux differential passed. An export of the committed sources with
empty Cargo and Laser build directories also passed `./check.sh probe`.
The subsequent independent macOS rerun confirmed this fix.

## F2. Shared text and snapshot check

The only vendored base file now comes unchanged from snapshot 006.
The check compares each file byte for byte with every snapshot and
requires a match to the newest. The text file matches 005 and 006.
Substituting snapshot 004 in a scratch copy yielded matches 003 and
004 and failed replay with a stale-file error.
The join includes the whole whitespace function, flags, pages and flag
lookup. Regenerating the Rust vectors left all 670 unchanged. The
generator checked every one of the 1,112,064 Unicode scalar values.
A clean export with RUST_TREE pointing to an absent directory passed
`./check.sh replay`.

## F3. Detecting bypasses

oracle/private.rs runs inside the stock and adapted paint modules in
scratch. It uses real turns, bound and dynamic publishers, the reader,
retained lists, typed and dynamic mounted values, window queries and
private scalar operations. Both probes agree on the 670 vectors and
30 additional observations. oracle/bypass.py discovers all 57 exports
from the generated bindings. It requires a successful K call to each
and checks every early return in a separate process. Of the 57 skips,
32 changed observations and 25 aborted the affected process. The
four scalar clear caller skips each changed output. The other six
caller skips each aborted. Replacing the dispatch call with the same decision in Rust
also failed with `unexercised adapter entries {'cp_paint_dispatch'}`.

## F4. Surviving mutations

The replay tests the three audited distinctions directly.

| Seed | Passing boundary | Other side | Edited replay |
|---|---|---|---|
| M2_shadow_inset | One 26-byte fixed-colour layer with inset 1 | Inset 2 is refused | 10 of 11 passed, exit 1 |
| M6_baked_overwrite | Typed kinds 1, 2 and 3 replace 10 with 20 | Fallback kind 4 retains 10 | 12 of 14 passed, exit 1 |
| M10_choices_gap | Three rows with indices 0, 0, 1 | Indices 1, 0, 1 are refused | 20 of 21 passed, exit 1 |

The typed overwrite also runs through preparation and public lookup
with two identical numeric keys. The ten audit edits have named
regressions. M9 reverses the input-order tie break in the new heap sort.
All 91 named mutations failed a test. Separate kmutate runs sampled
ten edits per production file. Before extracting the offset guard
all 60 samples were refused.
Rerunning motion after extraction changed the selected edits.
The final six reports show 58 refusals and two equivalent survivors,
with no timeouts. The first animation vector has a nine-byte name
and two stops. Replay checks every proper prefix, including lengths
17, 18 and 19 around the name end and 38, 39 and 40 around the first
stop. At line 56 equality leaves zero property bytes. At line 27
equality leaves zero stop bytes. Both cases already return zero on
the following checks. The motion sampling command exits 1 and both
edits remain recorded in the report.

Earlier samples during the first audit led to tests for
a single bucket, fallback order, short tables, header capacity, sort
order, all-cleared winners, parsed clear, forbidden role fields,
choice bounds and malformed dynamic counts. The five equivalent motion
mutations from the original audit retain their proofs in
mutation-survivors.tsv.

## F5. Repeated string allocation

A regression in the adapter probe first reproduced a logical length of
140,004 bytes after inserting “background” 10,000 times. All inserts
returned offset 4 and K used 18 bytes. Both writers now share a TextPool
that truncates its byte vector to K's used cursor. The same test checks
the id each time and a final length of 18.

## F6. Table and pool scaling

K indexes strings, retained payloads, registered bindings and dynamic
operations with growable hash chains. The baked table probes fixed
slots, mount membership uses binary search, and paint preparation uses
an in-place heap sort followed by a last-writer pass. The adapter lends
capacity. K owns all hash, equality, ordering and insertion decisions.
The ABI changes and capacity formulas are in NOTES.md.

oracle/scaling.rs validates all entries and records seven-trial median
build times. Measurements below are milliseconds from the differential
run. Shared-host timings are descriptive. Hash collisions still affect
worst-case lookup. The separate closed-choice deduplication retains
Rust's sequential search.

| Entries | Text | Baked | Reverse rows | Register | Retain | Dynamic | Mounts |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.106 | 0.040 | 0.170 | 0.049 | 0.077 | 0.066 | 0.036 |
| 2,000 | 0.239 | 0.084 | 0.429 | 0.143 | 0.202 | 0.193 | 0.079 |
| 4,000 | 0.476 | 0.210 | 0.916 | 0.263 | 0.375 | 0.345 | 0.166 |
| 8,000 | 0.936 | 0.358 | 1.915 | 0.422 | 0.635 | 0.584 | 0.347 |

## F7. Static-only paint rows

Before the adapter correction the private differential returned
InvalidPlan for three stock successes on a static-only table. These
were Option(None) on ordinal 158, “none” on 60 and “12% 0” on 179.
The dispatch argument now reflects table presence. The inline path
can clear or publish open components before requiring a dynamic
parser. The same probe covers absent, static and dynamic tables,
invalid text with and without a parser, the warning journal and
ordinary non-inline input. All observations match.

## F8. Cargo isolation and evidence of execution

oracle/integrate.py places stock-target and adapted-target in a fresh
work directory. The host generator uses the ordinary ABI. A separate
test binding in the runtime library logs entry names after a successful
K return. Each adapted package gets an empty trace and must populate it.
The check also compares named verdicts and the census digest with
stock. It still propagates stock failures.

Both adapted test packages recorded runtime calls. The plan suite
reached 34 distinct K exports and the dependent reached 10. Every
named verdict matched stock. Each plan run passed 457 tests and failed
only app_and_declared_fixture_plans. Each cost run passed 25 and
ignored six. Both emitted census files have SHA-256
`7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904`.
Stock enumerates 83 apps and 103 plans against 81 apps and 101 plans
in the committed Rust ledger. The integration exit remains 1.
