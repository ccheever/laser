# Response to the web split audit

The scope remains three partial implementations at rung 2, one replayed
test file at rung 1 and one untouched test at rung 0. The
[coverage table](coverage.csv) and [ownership table](README.md) identify
the Rust work. Keep Rust in production.

## F1 — clean checkout and base snapshot

The original gate stopped at
`AssertionError: (PosixPath('vendor/base/006/ascii.lsrk'), '007')`.
All nine inputs were byte-identical across these snapshots. Refreshed
them from 007. [Staging](oracle/check.py) compares each file with the
latest snapshot by content. It accepts identical files under a newer
number and refuses changed bytes. [Peer staging](oracle/siblings.py)
reads the current same-crate owners, including pages, directly. The
surface helpers now extend to the next top-level definition even when a
body contains a blank line.

A clean Git export with a new cache, no Rust tree configured and no lane
root passed `./check.sh k`. The script takes tools and output paths from
the environment. For the full gate, export RUST_TREE at the Exact3 pin
and run `./check.sh`. All generated replay inputs are in this directory.

## F2 — three accepted mutations

[The mutation checks](oracle/ranges.py) edit the staged source and run
only the corresponding family of Rust answers. Each witness must compile,
finish on all three arms and return false on each. An execution trap,
fuel exhaustion, entry error or compiler refusal cannot serve as a witness.

| Fault | Inputs on either side | First failed replay |
|---|---|---|
| m2, fail to follow fallback 1 to root | Root stays at 0. With two absent parents and flags [0,1], route 1 visits [1,0]. | chain 165 |
| m3, admit one document in forced-count mode | One [0,0,0] row fails in 177. Two rows pass in 179. | admitted 177 |
| m4, remove the greater-than escape trigger | The auditor's runtime `--><!---->` and pair `("-->","a->--x>-->")` emit 572 bytes. Standalone `-->` and `->` paths distinguish the closing sequence. | boot 221 |

The other direct checks restore the empty-tab bug and omit the final
template, import and byte. Their witnesses are tab 217, census 122,
boot 85 and runtime 0. The mutation records in [evidence](evidence.json)
include each changed unit's SHA-256 and the failing cases.

## F3 — Rust answers for the policy decisions

[The added Rust test](oracle/policies.rs) runs the original private
chain, shares, admitted and tab_panel_active_expr on four compiled
plans, including STACK from the assigned test. It passes an empty
expression through a real Scope. The pinned functions supply the expected
values, including the forced count and written-notfound paths. A fresh
harvest must equal the committed vectors. It contributes 12 chains,
38 admission decisions, four tab expressions, three sets of route rows
and five additional boots. K now derives static page flags through the
pages owner's predicate from the render policy and pages bytes.

## F4 — empty expression

Added the case first. The reduced run had three passes and one failure.
`test_web_split_empty_tab` returned false in Pilot and both native builds.
Removing the length guard exposed the same incorrect expectation in the
old shape test. Together the two tests check 108 bytes on a panel, failure at 107 bytes
of capacity and zero with the panel flag off. The committed Rust vector
also checks all bytes. The million-case native tab comparison covers
invalid UTF-8, capacity failure, no panel and empty and nonempty text.

## F5 — build diagnostics

The compiler log's interface hash cannot identify the source of a
mutation. The harness hashes the actual staged K unit, each implementation
file and the seven mutated units. It checks completed test entries and
observable results. No compiler change was made. The independent audit's
missing compiler notes and misleading log remain outside this group.

## F6 — growth of census and publication work

The K implementation now heapsorts indexes in place and searches the
sorted template keys by binary search. It also uses heapsort for route
groups and integrity paths. Original position breaks ties. The census
retains the last duplicate. A conflicting route stays excluded even
if its final value agrees with the first. [Order tests](oracle/order.lsrk)
exercise duplicates, conflicts, absent keys, end slots and omission.
The publisher reuses the caller's pair table for temporary path spans.

Run `./check.sh bench` for the loader and descending-key census.
At 40,000 templates and 40,000 documents the K median fell from 4,080 ms
to 27.61 ms across five retained pairs per run. Every output matched
the Rust BTreeMap and serde_json implementation byte for byte. See
[before](scale-before.json), [after](scale.json) and the [study](research.md)
for raw pairs, variation and memory costs. The group and path changes
have correctness tests only. The loader remains slower than Rust.
