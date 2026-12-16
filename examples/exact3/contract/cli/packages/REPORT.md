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
The independent audit confirmed those two rows. The new vectors,
fault comparisons and wider capture tokens leave the classifications
unchanged. See coverage.csv for per-file ownership and AUDIT-RESPONSE.md
for the individual findings.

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
  handles, the resolver boundary and OS access. A 64-bit attempt token
  now survives u32 rollover and rejects stale replies. The byte store
  and directory still require individual u32 loans.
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

The first clean rerun after the review ended with exit 1. I stopped
the permission sweep after two mutants looped. The store sweep also
found an unreviewed bound and a byte-count mutation missed by the
original compaction check. Both issues and the rerun are described
in AUDIT-RESPONSE.md. The same run had a timing difference outside
the assignment. Stock passed 2,274 and failed 117. The adapter passed
2,273 and failed 118. Only the adapter failed
`forma_rows_check::a_worst_case_write_is_checked_within_the_budget`
at forma_rows_check.rs:478 with `a breaking write: 11.653144ms`.
The original test measures exact_forma and contract_lower directly
and requires the best of ten CPU times to be below 10 ms. Neither the
threshold nor the named-outcome comparison changed.

The next clean run verified all 16 mutation records but failed the
same strict comparison. Stock passed 2,272 and failed 119. The
adapter passed 2,273 and failed 118. Only stock failed
`action_injects_grow_with_the_channels_they_reach` at growth.rs:191
with `4x the declarations took 7.06x the CPU time`. Both failed the
10 ms test. [oracle/audit-attempts.json](oracle/audit-attempts.json)
records the failed runs, failure lists and timing messages.

The final schedule runs the differential workload before either
Cargo suite to avoid overlapping it with only the stock run. The
generator and integration build use separate Cargo targets and the
lead's slot gate. The first sequential run still exited 1. Stock
passed 2,274 with 117 failures and the adapter passed 2,273 with
118. The same 10 ms assertion failed only in the adapter with
`a breaking write: 11.761056ms`. Eight isolated runs of that same
binary and test gave three failures and five passes. The controlled
run used `taskset --cpu-list 32,33 ./check.sh` for both arms on Linux.
CPU affinity is recorded in evidence.json. It is an experiment on
this host and is optional for the portable check. See evidence.json for
the pins, commands, per-operation counts, named failures, panic output
and traces.

* Eight native release builds and four Wasm links passed Lean checking.
  The native builds had 4,226 approved and 2,678 residual sites.
  Wasm had 5,638 approved and 2,686 residual. The joins share code,
  so these counts overlap.
* All 764 tests passed on native optimized, ASan/UBSan and Pilot.
  The Wasm groups passed 247, 162, 63 and 292 tests. Repeating the
  K-only build and tests with a nonexistent RUST_TREE also passed.
* The oracle compared 577 Rust records, including the initial counter
  state in the capture trace. The generator ran 1,000,000 rounds at
  seed 1133011. Each of 40 measured functions or operations ran at
  least 1,000,000 times.
  The 53,636,375 calls include retries. The separate boundary run
  had 806 byte cases. The original 100,000 additional predicate
  comparisons also passed. No ABI parameter is floating point.
* The probe rejected 31 poisoned replies and 31 separately linked
  Rust-answer substitutions. The latter must fail on the absent
  binding marker even when the value is correct.
* The verified mutation records cover 288 edits across 16 executable
  K files. The check refused 276. Twelve survived with reasons in
  mutation-survivors.tsv. No timeout earned credit. Of the 136 newly
  sampled edits, 127 failed the fixed replay. All nine others passed
  their generated comparisons. Retained results for the other 12
  executable files use the earlier replay only. The records-only
  frames.lsrk has no executable body.
* The original five JSON batches agreed on checksum 640000. Median
  elapsed time was 33.2 ms in Rust and 97.4 ms in K. Both had
  median peak child RSS of 10,752 KiB. This baseline measures only
  those predicates.
* Repository checks passed including 22 budget tests, issue formatting
  and 2,475 references in the metadata check.

## Integrated comparison

The controlled full check exited 0. Both Cargo arms exited 101 with
2,274 passes, 117 failures and four ignored in Contract. The dependent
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
remain unverified. The graph walk handles supplied documents. Its
tail still needs live design folding and package providers. The
analysis helpers do not supply a lowerer DeclaredView.

## Remaining work

NOTES.md lists the requested producer interfaces. The lane BLOCKERS.md
links each unfinished row to its missing capability, withheld line
count and a small case under repro/. Six examples illustrate remaining
boundaries. A seventh checks the repaired counter limit. All passed
on the three test arms. A separate static build showed that the
compiler exports the editable arena to C but generates no Rust
binding for it. No multi-gigabyte field was tested. The
evidence supports the bounded loans and seed used here.

Research records earlier failed attempts, including the first
provider guard, the build-directory conflict and the typed Wasm
cutpoint failure. The previous stock CLI launch failure cleared
after isolating the reference build. None of those failures is
counted as a refusal of a seeded mutation.
