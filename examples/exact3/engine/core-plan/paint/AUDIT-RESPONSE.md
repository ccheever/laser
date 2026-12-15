# Paint audit response

The five assigned files remain complete at rung 2. This audit used the
Rust pin fa6a2bcc with rustc 1.100.1. The verification below uses the
subsequent K compiler pin 9d7587d8. See evidence.json for the full pins,
commands, return codes, calls, counts and timings.

## F1. Clean builds and the Apple linker

The release oracle now sets CARGO_PROFILE_RELEASE_LTO=false before
invoking Cargo. Direct rustc links consume native objects and discover
dependencies from Cargo's JSON artifact stream. On macOS an explicit
SDKROOT wins. Otherwise xcrun locates the SDK, preferring an installed
26.x sibling. Vector parsing checks arity before zip for Python 3.9.
The Linux differential passed. An export of the committed sources with
empty Cargo and Laser build directories also passed `./check.sh probe`.
Apple hardware was unavailable for a native rerun.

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
25 additional observations. oracle/bypass.py discovers all 57 exports
from the generated bindings. It requires a successful K call to each
and checks every early return in a separate process. Of the 57 skips,
34 changed observations and 23 aborted the affected process. All were
detected. Replacing the dispatch call with the same decision in Rust
also failed with `unexercised adapter entries {'cp_paint_dispatch'}`.

## F4. Surviving mutations

The replay tests the three audited distinctions directly.

| Seed | Passing boundary | Other side | Edited replay |
|---|---|---|---|
| M2_shadow_inset | One 26-byte fixed-colour layer with inset 1 | Inset 2 is refused | 9 of 10 passed, exit 1 |
| M6_baked_overwrite | Typed kinds 1, 2 and 3 replace 10 with 20 | Fallback kind 4 retains 10 | 12 of 14 passed, exit 1 |
| M10_choices_gap | Three rows with indices 0, 0, 1 | Indices 1, 0, 1 are refused | 19 of 20 passed, exit 1 |

The typed overwrite also runs through preparation and public lookup
with two identical numeric keys. The ten audit edits have named
regressions. M9 reverses the input-order tie break in the new heap sort.
All 79 named mutations failed a test. Separate kmutate runs sampled
ten edits per production file. The final six reports show 60 refusals
and no timeouts. Earlier samples during this fix led to tests for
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
| 1,000 | 0.113 | 0.043 | 0.176 | 0.058 | 0.084 | 0.073 | 0.035 |
| 2,000 | 0.225 | 0.086 | 0.378 | 0.146 | 0.208 | 0.183 | 0.081 |
| 4,000 | 0.458 | 0.218 | 0.875 | 0.264 | 0.382 | 0.344 | 0.170 |
| 8,000 | 0.923 | 0.436 | 1.877 | 0.555 | 0.756 | 0.651 | 0.348 |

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
