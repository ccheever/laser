# Response to the contract-analyze audit

The audit of 95645d51d refuted the original completeness claim. I removed
the source-expression tests, fixed the observed differences and reduced
three coverage rows to partial. This is a lane rerun. Independent review
of the revised port is still pending.

## Reproduction

The report names a Linux scratch driver and case directories outside this
lane. The files themselves were unavailable here. I reconstructed inputs
from the snippets and case descriptions in the report, including typed and
hand-built Checked values. These are regressions for the reported 30
differences, without a claim of byte identity to the original corpus.

Commit 5ad08b18b added the regressions before the fixes in 33ffc968a.
The initial Wasm run differed from stock Rust on 109 of 705 comparisons.
The count includes paired check and check_all operations and extra control
variants. I also reproduced the NUL crash in the old adapter. Later, the
mutation review exposed another discrepancy. Commit 922591bca reproduced
four missing module-event hints before 6d7300661 fixed the element-name
offset. The table below uses zero-based vector numbers.

## Findings and checks

| Finding | Change | Evidence |
|---|---|---|
| F1, input kind | K uses ASCII case folding for control classification and reuses it in payload selection. | audit::cases pairs Selection and InputEvent, direct and through action props, across nine type strings. It checks both acceptance directions and payload text. |
| F2, nested calls | K retains the outermost enclosing call when reporting then-self-send. | Direct, one-hop and longer chains in audit::cases, plus m12. |
| F3, inferred argument types | K handles loop items and indices, list and option constructors, length, templates, conditional arms and function returns. | Typed and constructed examples in audit::cases, test_loop_bindings, test_resource_advice and test_invoke_in_loop. General inference remains a lib.rs limitation. |
| F4, quoted dots | K extracts the final segment from the rendered argument, preserving the closing quote. | Single and repeated dots in audit::cases and the hand-built Checked cases. |
| F5, debug text | The committed escape ranges come from the pinned Rust toolchain. K formats scalars and checks alphabetic initials with the base snapshot. | The full check regenerates and compares all 1,112,064 Unicode scalars. audit::cases and suggestions::propagation exercise diagnostic bytes, including combining marks, invisible characters and controls. |
| F6, textarea | K treats markup other than none as an editor. | Absent, none and markdown select diagnostics in audit::cases and audit::handlers. |
| F7, NUL | K quotes an embedded zero as 0xfe in text fields. The Rust transport restores it before constructing a String. | Five Windows shortcut cases in audit::cases, including repeated NUL. The old adapter panicked with length 8 and index 1646273122. |
| F8, surviving faults | The full check now includes all twelve reviewer edits and a passing control. | The fault table below gives the individual refusals. |
| F9, circular tests | Removed all 327 extracted guard tests and the generator. New differential cases run public operations and private reference passes. The K-only fixtures call the actual routines for workspace, state and order. The wire constant table also checks the caller's tag numbering. | 1,534 comparisons and 125 private tests. The two ledgers below replace the previous follow-up claims. |
| F10a, owners | The adapter sends one owner tag per entry. K selects the corresponding owner by state index and omits missing or arm-owned entries. | suggestions::cases exercises short, empty, root, instance and mixed arm-owner vectors. |
| F10b–f, projection | Incomplete type text now rejects a question-mark component. General inference and public type reexports remain partial. Rust still supplies type displays, lexical bindings, retained expansion, module markers and decimal spelling. | coverage.csv and research.md identify the boundary. The full comparison, entry trace and per-operation bypass tests measure what runs in K. |
| F11, evidence | Added Lean regression bounds, explicit calls to all 24 operations and generated chords. | Both targets must reach 3,219 approved and at most 1,230 residual sites. The current result is 3,221 approved and 1,228 residual. Standalone counts include 32 surfaces, 20 properties, 12 clock, 17 slot reads, 225 chord, 24 declaration, 29 Windows and 43 world checks. |
| F12, compiler | No silent defect was reported. Preserved the targeted compiler checks and verified on the updated pin. | Full native and Wasm builds, Pilot, sanitizers and all comparisons. |
| F13, limits | Kept the explicit ABI width and retry limits visible. They remain restrictions on the experiment. | Width, malformed tree and exhaustion tests, 4,485 loan probes and one-byte validation over all 256 byte values. No multi-gigabyte execution claim. |

## Reviewer mutations

The 32 existing changes and 11 additional edits must produce a byte
mismatch. For m09, crossing the list sentinel can consume workspace
without changing public output. The check compiles the edited routine
and requires a failure of the named three-arm test.

| Audit edit | Required refusal observed |
|---|---|
| m01, duration | vector 776 |
| m02, fullscreenchange | vector 778 |
| m03, stop | vector 826 |
| m04, PageUp | vector 1281 |
| m05, negative exponent | vector 917 |
| m06, local clock | vector 897 |
| m07, depth 128 | vector 910 |
| m08, 4,096 steps | vector 913 |
| m09, list sentinel | test_list_not_literal_set |
| m10, numeric parameters | vector 880 |
| m11, conditional shortcut | vector 205 |
| m12, line number | vector 595 |

## Mutation records

- [Historical follow-ups](oracle/mutation-followup.tsv) covers exactly
  the 421 former expression-only rows. I replayed the edits on 407
  surviving lines or expressions. Fourteen were replaced by new logic,
  with the corresponding regression family recorded. Repeated operator
  positions are listed separately within the row.
- [Per-file replay](oracle/mutation-replay.tsv) records each of the 342
  accepted edits from the most recent per-file sweeps. Follow-up checks
  include 110 public or private pass vectors, 17 capacity checks and
  202 private K tests. Thirteen have equivalence arguments.
- [Remaining equivalent edits](mutation-survivors.tsv) gives a reason
  for each of the 18 distinct edits across both sets. These arguments
  concern documents in the caller's wire contract. They are reviewable
  reasoning, not machine proofs. The counts for the two sets overlap.

The per-file command, batching method, timeouts and scope of the
integration evidence are described in [research.md](research.md).
