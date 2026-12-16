# Content audit response

## Integration review at aa4e82d684

The reviewer ran the Content sources from e91e8a5136 with newer shared
modules. The review confirmed the complete command implementation at
rung 2. Stock Rust and unmodified K agreed on all reviewer inputs. The
review did not reach a final Cargo result.

### F1. Duplicate Store meter

The old script appended the World copy of GsPresentWork after the
shared meter, causing LSR0102 at joined lines 9741 and 4852. Commit
72de2976c9 already applied the lead's with_meter to the World source.
It checks that the two layouts agree before blanking the World copy.
Commit 5b06e8014e also requires exactly one GsPresentWork in the result.
The join still includes the Game Data wire writer. A separate assembly
using the ordered manifests and shared projections reproduced the
joined bytes, with one GsPresentWork and one gd_describe. All three
base files matched snapshot 007. Content has no vendored base copy.

### F2. Seven surviving mutations

The second stock description now has 52 payloads. The replay compares
the status and every diagnostic byte. The middle column gives zero-based
edge indices, followed by the fault number in oracle/mutations.py.

| Review | Cases and fault | Observed distinction |
|---|---|---|
| M1 | 5–9, 220 | Under infinite bounds f32 infinity fails and the largest finite value succeeds. Fault 200 covers f64. |
| M2 | 10–15, 201 | The named one-field record refuses zero under an extent. The positional form accepts zero and one and refuses two. |
| M3 | 16–27, 202 | i32::MAX is positive and passes through 3e9. i32::MIN passes in the negative interval. |
| M5 | 36–39, 221 | Unsigned zero passes in negative zero through negative zero. One fails. Zero fails with a strictly negative upper bound. |
| M6 | 40–42, 222 | Byte 80 is −128 and passes in −128.5 through −127.5. Byte 81 fails. |
| M8 | 47–51, 223 | The last enum ends exactly at the table end. Child 999 fails at `value.far`. Its sibling accepts a byte. A truncated member table must fail before dispatch in the isolated enum test. |
| M16 | 43–46, 224 | For duplicate tag 42 the first member is a bool and the second is a byte. Byte two fails at `value.flag`, one passes and a missing byte names the first member. |

M1–M3 use the earlier changes in 9bc2428102 plus an explicit f32
fault. The sixteen additional stock examples in 5b06e8014e cover
M5, M6, M8 and M16. All seven exact changes failed in an isolated
three-arm run. The review found no wrong result in unmodified K.

### Continuing the partial Content row

Commit cc72dea0c8 moved the supplied-root filter, compaction and
repeated-key precedence into gc_content_seeds. It edits an array of
GcContentQueued borrowed across the call. The original host index
selects a retained typed value even when an earlier row was removed.
The stock restore fixture resolves two resources with reuse enabled
and five with the seeded bypass. Open makers, the Rc values themselves
and publication in Sim remain with the host. See BLOCKERS.md.

### Clean check at 754620623b

The complete Content check exited zero with fresh caches on Linux
using compiler 3214567e49. Both targets approved 2,894 of 5,183
sites. The K and Wasm bytes matched the independent build with
RUST_TREE unset. All 519 stock rows and 578 three-arm cases matched.
The replay rejected 231 targeted changes and eight guard changes.
The additional seed-31 sweep refused 35 of 36 and exited 1 for the
equivalent post-pop comparison documented in mutation-survivors.tsv.

Core passed 887 cases, Scene 127 and the selected Scene Text targets
27. All 55 assigned tests reached K. Scene Text exercised command
validation in a_numeric_wrapper_keeps_its_command_extent and other
unmodified tests. Each of the 63 installed bindings failed its
individual skip and wrong-answer controls. The whole bypass failed
too. This supplies local rung 3 evidence for the audited complete
file. The independent result remains the reviewer's rung 2.

## Earlier integration review at 03cc742837

### F1. Missing gd_describe

The audited join removed the data_codec import from shared/argwire.lsrk
without providing the wire error writer. It failed with LSR0102 at
joined lines 2806 and 2807. The earlier Content update added the lead's
wire projection. Commit 72de2976c9 resolves the public dependencies
before the lead's shared projection removes imports. It checks for
exactly one definition of gd_describe, the scalar decoder, setup and
shape registration. It also checks for duplicate declarations and
uses the lead's with_meter helper when the World join contains the
same Store counter. No compiler or shared provider was edited.

The new checkout includes the integration changes through aa4e82d684.
The separate sibling imports exercise the argument, payload, calls,
registration and wire modules. The group also verifies its base
dependencies against the newest snapshot by bytes. No local vendored
copy appears in STALE-BASE.tsv.

### F2. Missing command boundaries

The auditor found no wrong answer in unmodified K. The missing cases
are now in the stock harvest and the seeded generator. The K replay
checks both the result code and the complete UTF-8 diagnostic.

| Audit mutation | Stock cases in the edge graph | What must happen |
|---|---|---|
| A3 drops the finite check | 0–9 | Reject both infinities and NaN inside infinite bounds. Accept both finite extrema for f32 and f64. |
| A4 drops the named-record check | 10–15 | Reject a named wrapper as a numeric shape. Accept 0 and 1 through the identical positional wrapper and refuse 2 outside its extent. |
| A8 sign-extends 0x7fffffff | 16–35 | Accept i32::MAX in 0 through 3,000,000,000. Reject i32::MIN there and accept it in the negative interval. Check i16 and i8 boundaries too. |

The three exact changes are retained in oracle/mutations.py. The
seed-23 sweep also found two member checks and a text boundary.
The new isolated tests supply a truncated pair, an end offset and
a child at 2^32 or 2^32+1. The equality mutation now traps in the
isolated test. Dropping the width check returns the wrong depth
or aliases a valid child. The text test accepts an empty append at
the end and rejects a nonempty append there or any append past it.

The clean replay passed 560/560 and rejected all 220 targeted faults.
For each of 200, 201 and 202, the log recorded `pilot=Ok(0)` and
zero from each native arm. All seven isolated guard changes failed.
A second seed-23 sample refused 12/12 for each of command_value,
display and fragment. Two edits changed `..<` to invalid `..<=`
and failed parsing. The other results include the previously missed
width, member and append changes. The compiler pin and input hashes
are recorded in oracle/sample-9-inputs.tsv.

### Adapter and remaining coverage

The installer derives its call inventory from the final overlaid
sources, including the fixture and the Game Data hash. Each entry
has its own pre-call bypass and post-success replacement control.
The command and extent text buffers can now grow to u32::MAX
without jumping from 2 GiB to 4 GiB. Generated cases include
infinite bounds, both one-field record forms and both i32 extrema.

Work continued on partial src/content.rs. K now uses the published
GdsNotes and GdsFragment to construct the ordered arguments and
tagged receipt body for all eleven Content refusals. The host still
provides static string identities, typed game callbacks, retained
resources and the public Fragment. See BLOCKERS.md for the other
open source ranges. No partial source was promoted.

### Clean check result

With compiler 3214567e49 the clean clone of 3d17abacc9 passed the
full check on Linux. The build with no Rust tree configured produced
identical K and Wasm bytes. Stock and adapter agreed on 503 vectors.
The unchanged tests passed in Core (887), Scene (127) and the selected
Scene Text targets (27). The last group exercised both the command
walk and its diagnostics. Every one of the 55 assigned tests reached
K. This restores local rung 3 evidence for command_value.rs after
the independent audit confirmed rung 2.

There were 62 installed bindings, 62 detected skips, 62 detected
wrong results and one detected whole-adapter bypass. An independent
count assertion caught the first receipt reporting only 12 bindings.
The final writer keeps the installed list separate from each bake
test's calls. Reissuing the receipt changed only that count.

## Earlier review at f871cbfb9

The independent review of f871cbfb9 confirmed the command-value port
and found five gaps. The lane merged 2cd2451f3 and 3b5476346. The
group's coverage table uses wc -l counts. The coordinator owns rung 4.

## F1. Release Wasm bake validation

Before editing the adapter I compiled the original and adapted
`LookBake` and `look_bake` definitions for wasm32-unknown-unknown with
debug assertions disabled. The fixture supplies a bake with description
9 to a game whose description is 7. The probe counts description calls
and returns 1 for an accepted bake, 0 for no bake, or the refusal number,
plus 1,000 per call. The original returned 1 and the adapter returned
1,752. The probe stopped with `1752 !== 1`.

The adapter now conditions the description field, constructor field
and accessor on the same configuration as Rust. It passes the delivery
flag to K and compiles the description hook only for development.
The delivery scopes use the row's constants without referring to a
development LookRows table, recorder or Look dependency.

`oracle/adapter/bake_probe.py` and `bake_probe.mjs` now get 1, 1, 0
for mismatched, matching and absent bakes on both sides. Both layouts
are eight bytes. The probe checks the arguments to all three calls of
the production Wasm K request function. The native harness and
`test_gc_content_asset_guard` test a successful description and a stale
one that must return E0752. The K delivery tests exercise all three
scope entry points. The release Rust probe isolates bake selection.
A separate release target check exposed an unconditional import of
the development-only Description and Node types in authoring/projection.rs.
The adapter now gates the projection module with the same configuration
as command_value. With the Wasm standard library available, check.sh
also runs cargo check for the complete adapted core library in that
configuration. See `rung2.release_core_typechecked`. The complete
typed Rust presentation pipeline has only run natively.
The look_read.rs row is partial at rung 3.

## F2. Positional-record arity

The Rust harness now constructs a Leaf(3) followed by a positional
record with zero, one or two members referring to the leaf. The stock
`numeric_record` vector is 0, 3, 0 with zero representing None.
Changing `nodes[at+2]!=1` to `nodes[at+2]==0` failed
`test_gc_content_record_arity` on all three engines. The check keeps
the exact M9 fault in oracle/mutations.py.

## F3. Detecting a stock Rust look_bake fallback

The new `bake_guard` vector exercises the same listing with two games.
Both `gc_content_describe_request` and `gc_authoring_look_bake` have
individual skip controls. Each control requires its own skip marker
and a changed result or failure. I substituted the original Rust body
in a separate scratch workspace. Its answers still matched the vectors,
but skip.py failed with `AssertionError: ('gc_content_describe_request', b'')`.

The receipt also requires the two calls in order on each of
`look_bake::finalized_assets_use_the_same_description_at_export_and_session_creation`
and `look_bake::seeded_asset_omitted_from_export_is_refused_at_session_creation`.
Calls to other bindings cannot satisfy this check. See `rung3.bake_calls`.
I removed each required entry and reversed their order separately
in both tests, using a scratch copy of the trace. All six changes
prevented receipt generation. Restoring the trace reproduced the
original receipt byte for byte.

## F4. Due-tick boundary

The Rust harness records partition points of empty, singleton and
repeated-tick queues at 0, 4, 5, 6 and u64::MAX. For [5] the expected
positions are 0, 0, 1, 1, 1. The M8 change from <= to < failed both
`test_gc_content_due_1` and `test_gc_content_due_5` on all three
engines. This check now runs at rung 2.

## F5. Evidence after integration

The check took the pins from the environment, captured rustc --version
in the game workspace and verified the merged 72-file join on native64
and wasm32. Each target has 2,182 approved and 1,748 residual sites.
The joined SHA-256 is
`e5fffad6287d1c31242db6671d2e25a5fc5d089d69a2ed67d5128d35b8326387`.
The current compiler pin is 9d7587d8. The update also removes the
Python 3.10 requirement from the new fixture and disables Cargo's
release LTO for the separate rustc benchmark link.
The separate build with RUST_TREE unset reproduced the same K and Wasm
bytes. No Content directory appears in STALE-BASE.tsv. The group has no
private base copies. The shared provider files belong to their owners.

## Additional work on partial files

The adapter previously iterated over command tools, assembled outer
field paths and formatted errors for authoring.rs. K now selects each
tool and writes the complete error text, including nested defaults.
The Rust harness records full command extent errors and the three K
engines compare the UTF-8 bytes. The authoring adapter loans the
description and storage and returns a Rust String. Game-specific
reflection, metadata and public graph construction remain in Rust.
See BLOCKERS.md for the other ownership boundaries, including the
checkpoint case that makes no Content call.

## Mutation follow-up

`SAMPLE_SEED=19 SAMPLE_SIZE=8 SAMPLE_JOBS=1 oracle/sample.sh` repeats
the six-file sample. The driver invokes kmutate inside a copied group,
joins the staged provider declarations and runs the three K test arms
against the committed vectors. Each unmodified control passed. The
final samples in oracle/sample-review.tsv detected 46/48 edits with
zero timeouts. The two equivalent changes are documented with their
boundary arguments in mutation-survivors.tsv, along with M2 and M10
from the independent audit. The sample exits nonzero for survivors,
including equivalent ones.

| Additional fault | Regression in oracle/audit.lsrk |
|---|---|
| Duplicate listing ties and selecting Look for engine columns | listing_order, sort_kinds |
| Invalid length of any one of the six description tables | table_strides |
| Queue layout, full queue and next admissible position | queue_space |
| Negative, zero and fractional lower endpoints, upper endpoint at 2^64 | unsigned_lower |
| Empty field name at the end of storage and past-end offset | empty_field |
| Canonical and noncanonical low-bit encodings | low_bit |
| Trailing input before capacity checks or output writes | part_trailing |
| First, next and absent command role | tool_selection |

M1 and M3 through M7 already failed the independent checks. The new
tests supplement those checks. The sampled faults do not constitute an
exhaustive search.

## Earlier verification

A fresh archive of 4521d43f7 on Linux passed ./check.sh and retained
the same checkout digest. The final replay passed all 463 cases and
caught all 134 targeted mutations. The adapted core passed 887 tests,
Scene passed 127 and the selected Scene Text targets passed 27.
All 12 bypass controls were detected. Of 55 assigned tests, 54 reached
a Content binding. The no-content checkpoint remains entirely Rust.
See REPORT.md for the counts by rung and the separate combined ledger
failure on Delivery's prior compiler pin.
