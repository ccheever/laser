# Tab selection experiments

The first workload is Tree::to_open on the boot family's 2, 3 and 5
tabs in both orders and seeded trees. The seed harness takes the counts
and list order from tabs_tests.rs and the selector verbatim from tabs.rs.
116 trees matched on all three arms and in Node. These are projected
inputs. The boot projection does not exercise the renderer. Lean kept
25 runtime checks on the native selector.

The algorithm creates entry links in reverse order in a local arena.
A forward traversal of the entry array alone would visit late filled
holes in the wrong order. Waiting entries use insertion order and each
tablist uses document order. The arena dies at return, including refusal.
The external representation interns strings once per call.

The baseline includes the Rust result strings and conversion back to
ids. K builds its links from the projected rows and reuses caller result
capacity. Both check all outputs. Neither times plan evaluation, interning
or row rendering. Peak RSS includes both input representations. Shared
host load and these boundary differences preclude a parity claim.

## Plan and window providers

The standalone build imports CpInstruction and CpLiteral from the frozen
types module. It projects the existing Format 7 decoder and bytecode
scan for cp_literal, both already supplied by the joint graph. The group
stand-in cp_tabs_direct implements the two six-byte loads from selection.rs.
The plan's strings are admitted UTF-8. The selector compares the eight
bytes of tabpanel at the validated span. The plan scan follows nested
arm parents and stops at the first key even when no back action exists.
Hoisting dynamic counted-loop bounds let the native library pass Lean.

The window bridge loans candidate paths and counts rather than rendering
rows for inspection. The projection returns node, parent, direct, panel,
hole and virtual-window columns and a separate top list. Rust still
owns typed facts, strings, callbacks, cell sets and row installation.

## Mounted traversal and differential tests

K sorts child links while building the mounted forest. An arena of
frames records each next sibling and whether the region has been
inserted. Entering a mounted node emits its index and its parent's
index. Zero requests the rendered rows. The caller evaluates bindings
only for the nodes in this order. A failed evaluation leaves the
surrounding Scope responsible for restoring and merging read sets.

The original tests and seeded Rust trees produced 4,654 observations
across five projections. The corpus retains the case names and counts,
and checks deterministic answers on repeated inputs. It has 35 unique
plan scans, 835 occurrence projections, 10 mounted traversals, 13 window
decisions and 184 opening queries. A single call's intern table keeps
string identity, including the empty string. This projection loses
the actual bytes at the opening boundary. Raw keys and spans remain
in the earlier occurrence vectors. No trace proves a long-lived borrow.

The native and wasm suites initially diverged at build time. Lean
rejected the fact replay loops with indexed bounds. Naming the top
count and fact word count before the loops fixed the build. Four
sampled faults initially survived. An out-of-range derive adjacent
to a string span, a missing NavigationBack and an empty destination
now exercise the formerly missed branches. See oracle/sweep.tsv.
The sample is six faults per production file and does not estimate
coverage of every possible mutation.

## Limits and results on update 7

The trace adds observers around private Rust code in a disposable tree.
The original tabs_tests.rs stays byte-identical. Of 24 tests, 22 reached
one or more projections. The layout assertion in
`a_tab_fact_has_no_window_path_storage` and the region allocation
assertion in `a_region_makes_nothing_of_a_row_with_no_unit` produced
none. Both still ran in stock and adapter suites. The extra capture case
provides seeded trees. State tests cover dispatch and refusal separately.

The final 65 tests passed in optimized, checked sanitizer and Pilot
execution and in Node. A million seeded direct-reader inputs matched
Rust natively. All 19 generated-binding bypasses tripped their probes.
These are checks on individual entry points. They do not establish
that every original test called every entry point. The 22 explicit
source faults and the 36 sampled edits were all refused, including
the final zero-capacity mounted output test.

The native library kept 238 checks after 277 approvals. The wasm32
replay kept 321 after 1,595 approvals. The parent join of 13 groups
passed Lean verification with 9,871 of 17,239 sites approved.
The combined graph check covers helper compatibility only.

The five alternating pairs in baseline.json each ran 184 trees for
256 rounds, verifying 84,224 ordered sites over 47,104 calls per arm.
Median elapsed times were 119.981 ms in Rust and 46.740 ms in K.
Median process peak RSS on macOS was 3,293,184 bytes in Rust and
2,949,120 in K. The range was wide, including a K run over 208 ms.
The cost of a whole turn, refusal or retirement remains unmeasured.

The two integration runs agreed on all 637 outcomes and their generated
census files matched byte for byte. Each generated 83 apps and 103 plans.
The checked-in ledgers have fewer apps and plans. Both runs exited 101
on the census assertion. No ledger was changed. Details and command
output are in evidence.json. Full ownership also depends on the typed
row, callback, window and publication operations in BLOCKERS.md.
