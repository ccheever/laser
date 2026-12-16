# Contract CLI packages

Partial port on Exact3 fa6a2bcc0b and Laser 3214567e49. The stock
Contract suite fails on this checkout. Matching those failures can
establish parity for a partial adapter. It cannot establish rung 3.

| Highest evidence | Files | Assigned Rust lines | Scope |
|---|---:|---:|---|
| 3 | 0 | 0 | No full replacement |
| 2 | 7 | 2,486 | 159 complete, 2,327 in five partial files |
| 1 | 1 | 1,291 | All 16 packages.rs cases reached K |
| 0 | 2 | 1,403 | Incomplete design and icon traces |
| Total | 10 | 5,180 | Assignment counts from BRIEF.md |

The counts measure whole assigned files. Only json.rs and
permissions.rs have complete K ownership within the loan interface.
This pass expanded five partial rows. It did not raise a row's status
or rung. See coverage.csv for per-file classifications.

## What moved

* **declaration.rs** now constructs typed field and type-expression
  rows in K, follows shape option paths and checks bytes reachability
  through recursive definitions. The adapter also uses K shape rows.
  A K arena owns the decoder stack for pre-parsed Values. This removes
  repeated serialization from permission, image, group and agent calls.
  Rust still owns preflight, File construction and module policy.
* **package_views.rs** now uses K to order and deduplicate matching
  view tags. Rust owns the Plan and the final BTreeSet type, discovery,
  selection and lowerer descriptors.
* **implementation.rs** now uses K to order export keys, format
  selected owners, check endorsed targets and hash original bytes.
  Rust retains resolver calls, target policy and the shared shape merge.
* **files.rs** now uses a K binary search over a component-aware path
  index. Stable capture IDs preserve Arc identity. Rust retains Arc
  handles, the resolver boundary and OS access. The attempt counter
  and single-loan capacity are narrower than a 64-bit Rust process.
* **schema.rs** now feeds K operations into module construction in
  order, retaining the completed prefix before a later malformed
  operation. K writes requests. Rust still decodes local commands,
  streams and published values and admits the resulting modules.

## Evidence

Before editing, the existing check reproduced 450 cases on each of
three builds and Wasm, 100,000 generated predicate comparisons, 19
negative controls and the unchanged Lean counts. The retained sweep
had 167 refusals in 176 edits. Stock had 2,272 passes, 119 failures
and four ignored. The linked suite had 2,273 passes, 118 failures and
four ignored. Only stock failed
`regressions::interrupted_publication_recovers_before_retrying`
with `Too many open files (os error 24)` at preflight/regressions.rs:766.
The previous gate exited 1. Both dependent runs passed 19 tests.
See oracle/before.json for the full failure lists and output.

The new default check uses the lead's slot gate. The generator and
the two Cargo arms use separate build trees. See evidence.json for
the pins, commands, per-operation counts, named failures, panic output
and traces.

* Eight native release builds and four Wasm links passed Lean checking.
  The evidence records approved and residual counts separately for each
  build. The joins share code, so these counts overlap.
* All 742 tests passed on native optimized, ASan/UBSan and Pilot.
  The Wasm groups passed 225, 162, 63 and 292 tests. Repeating the
  K-only build and tests with a nonexistent RUST_TREE also passed.
* The generator ran 1,000,000 rounds at seed 1133011. Each of 40
  measured functions or operations ran at least 1,000,000 times.
  The 53,636,375 calls include retries. The separate boundary run
  had 806 byte cases. The original 100,000 additional predicate
  comparisons also passed. No ABI parameter is floating point.
* The probe rejected 31 poisoned replies and 31 separately linked
  Rust-answer substitutions. The latter must fail on the absent
  binding marker even when the value is correct.
* The verified mutation records cover 224 edits across 16 executable
  K files. The check refused 213. Eleven survived with reasons in
  mutation-survivors.tsv. No timeout earned credit. The separate
  records-only frames.lsrk has no executable body.
* The original five JSON batches agreed on checksum 640000. Median
  elapsed time was 33.2 ms in Rust and 97.4 ms in K. Both had
  median peak child RSS of 10,752 KiB. This baseline measures only
  those predicates.
* Repository checks passed including 22 budget tests, issue formatting
  and 2,371 references in the metadata check.

## Integrated comparison

The default check exited 0. Both Cargo arms exited 101 with 2,273
passes, 118 failures and four ignored in Contract. The dependent
exact-agent-mcp passed all 19 tests twice. The named outcomes agree,
including all 51 passing and four failing cases in this group. No
failure was introduced or removed. The extra stock file-limit failure
in the earlier baseline did not recur.

The packages.rs input threads made 3,182 placement calls in 16 of 16
cases. At lines 308, 518 and 707 the original tests reported
`core boot refused: Refused(Fault(MalformedStyle))`. The assertion at
line 1068 printed `Frame { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }`.
The initial filtered stock run had 123 passes and these same four
failures. The group has no runtime replacement for them.

Design cases made 112 placement calls from 11 of 15 test threads.
Icon cases made 77 calls from 10 of 21. Additional reader and typed
traces did not cover the missing cases. The graph and watcher inputs
remain unverified. Their upstream graph and analysis groups have
coverage ledgers only. The existing shared graph helpers consume path
and owner decisions made elsewhere.

## Remaining work

NOTES.md lists the requested producer interfaces. The lane BLOCKERS.md
links each unfinished row to its missing capability, withheld line
count and a small case under repro/. Seven examples reproduced the
current boundaries in all three test arms. A separate static build
showed that the compiler exports the editable arena to C but generates
no Rust binding for it. No multi-gigabyte field was tested. The
evidence supports the bounded loans and seed used here.

Research records earlier failed attempts, including the first
provider guard, the build-directory conflict and the typed Wasm
cutpoint failure. The previous stock CLI launch failure cleared
after isolating the reference build. None of those failures is
counted as a refusal of a seeded mutation.
