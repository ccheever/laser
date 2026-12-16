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

## Additional mutation sampling

The fresh sample used seed 7 and eight changes in each of arms, census,
documents and publication. The first pass found four more survivors.
The new tests exercise both sides of each guard.

| Mutated condition | New check |
|---|---|
| arms 211, ignore failed fact validation | arm_shapes checks invalid UTF-8, an incomplete name and valid empty facts |
| census 83, ignore the URL capacity check | census_capacity tries every smaller destination and an exact fit |
| publication 88, skip module span validation | publication_spans checks invalid name and module text, a truncated module and the valid original |
| publication 132, reject end equal to document length | document compares the three output bytes at exact end and rejects an overrun, zero length and a reversed range |

The sampler reported only the operator on line 132. Inspecting its staged
copy showed `end>=html.len`. The split and census checks also test status
codes. The first dynamic capacity loop failed Lean certification on the
wasm test program. [The bounded rewrite](oracle/boundaries.lsrk) keeps
all the same capacities and the exact fit.

Each affected sample was repeated with the same seed. The line, source,
operator and replacement matched the original sample. All 32 fresh changes
were refused. The unchanged initializer, library, runtime and selector
retain 12 refusals at 335a4d45, with [signatures](oracle/retained.json)
checked before reuse. Four range edits across both samples made invalid
syntax. A refusal from the sampler alone does not prove a failed assertion.
There are no surviving changes in the final sample and no equivalence
exceptions. This sampling leaves untested changes.

## Gate on 3214567e

The initial full run included the four surviving changes above. The repeat
runs used `./oracle/audit.sh` for the affected files and `./check.sh verify`
for the expanded replay. The two builds had identical production K,
production wasm and seven targeted mutation reports. A clean Git export
also passed the final 254-case K-only run. The
[collector](oracle/report.py) checks the production source hashes, replay
hash, counts, pin and harvest before combining staged results. It preserves
integration failures. See the [handoff](REPORT.md) for the totals, including
the failed Rust runs.
