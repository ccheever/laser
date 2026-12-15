# Content audit response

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

## Final check

A fresh archive of 4521d43f7 on Linux passed ./check.sh and retained
the same checkout digest. The final replay passed all 463 cases and
caught all 134 targeted mutations. The adapted core passed 887 tests,
Scene passed 127 and the selected Scene Text targets passed 27.
All 12 bypass controls were detected. Of 55 assigned tests, 54 reached
a Content binding. The no-content checkpoint remains entirely Rust.
See REPORT.md for the counts by rung and the separate combined ledger
failure on Delivery's prior compiler pin.
