# Expression parser audit response

The original verdict was REFUTED. Before changing the parser, I ran
the new inputs against the earlier adapter. Fourteen of 24 comparisons
differed, including all three public parse errors. The pre-fix K replay
with the reviewer's M8 fault passed only 303 of 316 tests. The smallest
adjacency witness, ast_158, failed on all three backends.

## 1. Ternaries followed by percent

In expr.lsrk the else reduction now records the completed node and
returns to its caller. The outer binary loop can no longer reinterpret
an unconsumed unit suffix as a remainder operator on the ternary.

- Grammar cases 152–154 and 164 check the tree, stopping token,
  occurrence ranges and exact errors for a property, a platform key,
  a parenthesized negative number and nested ternaries.
- oracle/audit.txt also covers the braced view let header and both
  complete component and function inputs. The public parser now
  diagnoses the percent token at the same location as Rust.
- The targeted fault named **ternary completion** reinstates the old
  transition and must fail ast_152.

## 2. Template error effects

template.lsrk now commits deferred method, free-call and migration
effects only at the fragment whose expression succeeded before a
trailing-token refusal. Its names, holes and occurrence ranges are
rolled back. driver.lsrk restores every enclosing fragment's own
checkpoint when its child failed. This preserves earlier successful
siblings and prevents a nested free call from overriding the public
template diagnostic.

Grammar cases 155–157 and 165–170 compare side effects and diagnostics
on both sides of the commit point. The native audit compares the
actual data, including the failing function with nested length(x).
The public error is syntax-template-expr at line 1, columns 38–39.
The targeted **fragment holes** fault must fail ast_155.

## 3. Percent adjacency and M8

Grammar cases 158–163 cover a space before percent, adjacent percent,
a negative operand, platform and ordinary attributes, and spaced
modulo inside an else operand. The **percent column adjacency** fault
removes precisely the column check in cs_p_at_percent_unit. It must
fail ast_158. The normal native generator now emits these shapes in
expression mode as well as running separate physical-unit tests.

## 4. Shared base snapshot

The input directory contract/syntax/vendor/base belongs to the lead.
It still has the 004 marker in the integrated checkout. This lane's
write scope is expr/. The exact shared-directory refresh requested
from the lead is in NOTES.md.

Both build and mutate use oracle/base.sh before joining. The group's
scratch copy uses the repository's base/refresh.py to recognize the
input files, upgrade published old copies, verify the newest snapshot
byte for byte and set the scratch SNAPSHOT marker. The first run
replaced text, radix and number. Fields was already identical.
The check prints the matches and records the verified snapshot and
hashes in evidence.json. Altering number.lsrk in a scratch fixture
caused the refresh tool to reject the unknown copy. This check covers
the expression group. A separate caller using the parent join directly
still needs the lead's update.

## Adapter ownership and independent inputs

enums.lsrk supplies the diagnostic and replacement text for retired
else arms in the expression log. The Rust adapter reads the two
returned ranges. Grammar and Wasm replay check their contents,
the native probe compares the resulting edit and diagnostic,
and the **retired arm edit** mutation must fail ast_171.

The check compares 30 directed cases and an additional 1.2 million
seeded mixed inputs. The latter combine percentages and failed
interpolations with calls, lists, matches, attributes and view lets.
They supplement the 38 direct adapter probes and the UTF-8 test.
Each direct probe still requires a K call and rejects an early return.
The generated stream is independent of the reviewer's unpublished
fuzzer.

## Further mutation witnesses

Two samples per implementation file use seed 20261215. The first
sweep found nine gaps. The table names each changed expression and
the test added for it.

| Source | Change | Witness |
| --- | --- | --- |
| store.lsrk 71 | Return false after writing an event | event_loan checks the boolean, payload and exhausted retry |
| frames.lsrk 100 | Return false after saving a discard frame | discard_checkpoint verifies save and restore |
| flow.lsrk 118 | Skip the request for a discard scope | discard_request checks the command and cursor |
| vnext.lsrk 44 | Accept an unknown identifier as a unit | identifier_units tests adjacent px, unknown pq and gaps |
| annotations.lsrk 91 | Accept a field name instead of a binding | surface_75–80 compare reserved and valid inline parameters |
| arguments.lsrk 33 | Invert the tag condition on shorthand arguments | shorthand_modes and six native comparisons |
| nodes.lsrk 2 | Skip the discarded child | discard_node checks the child request and CST interval |
| nodes.lsrk 83 | Request a second style body | style_completion checks the final constructor |
| dispatch.lsrk 69 | Drop the field descriptor | K and Wasm check the field and variant descriptors |

## Verification

A fresh archive of 6005bfd4a passed the complete check on Linux
x86-64. All 64 files in the archived group kept their hashes.
The native and Wasm builds also passed without RUST_TREE. The
full run used Rust 1.100.1 and compiler 9d7587d8. See evidence.json
for the recorded pins, hashes and counts.

All 329 three-arm checks and 22 targeted faults passed. The native
comparison matched every directed case, all 1.2 million mixed inputs
and 38 million direct calls. The Cargo suites passed 167 syntax tests
and one contract-validate test. The complete repeated mutation sweep
rejected all 32 changes with zero timeouts. Its per-file results are
in oracle/mutations.tsv. No sampled mutation remains unexplained.
macOS arm64 was unavailable for this run.
