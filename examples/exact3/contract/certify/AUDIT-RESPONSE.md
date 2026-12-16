# Response to the contract-certify audit

## Third audit (reviewer opus, laser 549c1a092f, compiler 335a4d45)

The audit rated certify VERIFIED WITH GAPS. It found no wrong result
in 690 edge outcomes and about a million generated inputs per entry, and
all seven of its mutations were refused. It noted two gaps. The check
stopped at stage 1 at the audited revision (G1), so the later stages
went unobserved there. Answers for the analyze owner's new empty-name
and NUL encoding were never aimed at. Building such an input turned up
a wrong result, fixed below. Vector numbers are zero-based lines of
oracle/vectors.txt.

| Finding | Change | Check that covers it now |
|---|---|---|
| G1, four vendored analyze files no longer equal their owner | actions, frame, tree and walk re-vendored unchanged from contract/analyze at HEAD (46effb210b), with what they now call: chords, format, eval, values and data/escapes, also unchanged. cc_only refuses (asks for space) when the check loan has fewer than two words per 25 bytes of frame document, because the new ca_first_forbidden indexes two words per write row. | Stage 1: 38 of 38 vendored files equal their owners, base equals snapshot 006. |
| G1, the owner's encoding of empty and NUL names, untested | The new owner code writes a NUL in a name as byte 254 and an empty chain member as the lone byte 253, and analyze's Rust adapter decodes both. certify passes analyze's chains into its own frame document and reads analyze's answer in K, so the bytes leaked: K answered `via go -> \xfd -> write y` where Rust answers `via go ->  -> write y` (vector 414), and `\xfe` where Rust has NUL (vector 430), and the adapter panicked in from_utf8. Neither byte occurs in UTF-8; cc_unframe now decodes both, on chain members and the cycle reason going in, and on the message and written slots coming out. | Vectors 414 to 431, each built into the AST, since parsed source holds neither name: `""`, NUL, `a\0` and `help` as callee, caller and After target, written slot, allowed slot, and the action of a send cycle. Committed failing (90597eb67d, 5217be49a0), passing from 731b28596d. |
| Later stages unobserved at HEAD | The whole check reran at HEAD on compiler 3214567e (update 7). | evidence.json; see "Checks on 3214567e" below. |

coverage.csv now gives each file's physical line count (`wc -l`; every
file ends with a newline). The audit noted that all seven counts were
one too high.

### Checks on 3214567e

The run recorded in evidence.json is at the merge of origin/port/exact3
aa4e82d684 (base copies equal snapshot 007, the new newest). The check
exited 1 only at the dependent suite, where the adapter and
stock both report 114 passed, 6 failed, 16 ignored with the same
failures. Lean certified 3,106 of 6,344 sites on each target. All 432
vectors matched in Wasm, in native code, at each vector's smallest
workspace, and in `laser test` across Native -O3, ASan/UBSan and Pilot
(469/469 with the private tests). 25/25 seeded mutations were refused.
The generated differential ran in two shards. It covered 1,000,002
property certifications, 1,000,000 requires_discharged, 1,000,064
certificate documents and 1,000,000 linear systems (98,936 Rust
panics), with 0 differences. 184/184 public vectors matched through the adapter. With
K skipped, 2 of the 3 crate tests fail, and public vectors differ on
every request op (all of ops 0 and 3, 6 of the 10 op-1 vectors).

The first full run on this pin stopped at the adapter stage (adapter
0/0/0). The public comparison reads oracle/main.rs when it runs, and I
was adding vectors 414 on to that file mid-run. The comparison's panics
were the G1 bug above, reached through those new cases. The run
recorded here came after the fix.

Update 7 changed how `laser test` reports. check.py now requires
`--json` with `ok` true, no entry errors, one complete entry, and every
expected test passed (`--native-timeout-ms 3600000`).

### Mutations on 3214567e

The vectors, the minima and frame.lsrk changed, so kmutate swept every
file again (seed 1, at most 40 faults per file). The first sweep found
19 survivors in 391 faults. Sixteen keep their recorded explanations.
Three were new, all in frame.lsrk:

- line 19 (`pos>d.len` made `>=`) is equivalent, and is explained.
- line 50 (no refusal for an empty tmp loan) and line 90 (going on after
  the frame document fills tmp before its last write row) both trap
  instead of refusing, but only far below the loan's minimum. The
  driver probed only the minimum and one word below.

oracle/mutate.py now also runs each loan at half its minimum and at
zero, where a mutant must answer correctly or refuse without a trap.
The unchanged copy passes. The two mutants are refused at vector 24
(tmp 0) and vector 114 (tmp 181 bytes). The old explanation for
frame.lsrk:115 was dropped: the sample no longer reaches that fault.

The second sweep, under the stronger driver: 391 faults, 374 refused,
17 survivors, each explained in mutation-survivors.tsv, and the driver
passed.

## Second audit

The second audit (reviewer neon, laser f871cbfb9, compiler 2f0700f0)
refuted the port. Every finding below is fixed or, where Rust still does
work, the coverage row says so. The fixes were rechecked on compiler
9d7587d8 (update 4), after merging origin/port/exact3, and the whole
check rerun on 91ed8193 and again on 335a4d45, the pins rolled out during
that work. The independent
re-audit is still to come; nothing here is a review of my own work.

Vector numbers are zero-based lines of oracle/vectors.txt.

### Findings and checks

| Finding | Change | Check that covers it now |
|---|---|---|
| C-F1, early Farkas witness lost to a later-row overflow | cc_inequalities stops normalizing at the first witness or at the budget, as solve_farkas returns there; singleton rows still feed bounds. A row past the budget now reaches the solver as a stand-in so its debit fails where Rust's does. | The audit's reproducer at limits 51 and 0 (harvest `linear`, C-F1 comment) and the budget cases after it; the generated differential's 1,000,000 linear systems with i128 extremes and duplicate terms. |
| C-F2, cert-m2 (finite guard dropped) | The NaN case needed a captured number parameter whose name is also a state's pre-value symbol. | Vector 105 (`nan` after `go`, both caps) refuses cert-m2. |
| C-F2, cert-m8 (`h[5]-%1` made checked) | None needed beyond the vector. | Vector 73 (`limit 1<<32`) refuses cert-m8. |
| C-F3, the check accepted an adapter that never calls K (R9) | check.py stage 6 rebuilds the binding so it answers without calling K (an Unknown verdict with an empty reason, `requires_discharged` true) and fails unless the crate tests or the public comparison differ from Rust for every request op. An adapter replaced by stock Rust also fails it, since poisoning K then changes nothing. | evidence.json `rungs.3.k_skipped`. |
| C-F4, stale base copies and no debug table | Vendored base refreshed to snapshot 006; analyze, certify-validator, types and syntax copies refreshed from their owners. check.py stage 1 compares every vendored file with its owner and every base file with the newest snapshot, prints the snapshot it equals and fails otherwise. It also runs oracle/debug_table.rs. | evidence.json `rungs.1.vendored`, `rungs.1.debug_escape_table`. |
| C-F5, Debug text formatted in Rust | Unchanged: the adapter still formats `format!("{c:?}")` and `format!("{p:?}")`, which K hashes into the cache key. | coverage.csv keeps lib.rs partial and names this remainder. |
| C-F5, serde_json decoding the certificate | K now publishes each certificate as words after its own checker accepts the JSON; the adapter assembles the Certificate fields without serde. serde_json is only a dev-dependency of the comparison example. | All vectors with certificates, the public comparison, and the 1,000,000 generated property certifications (their certificates are compared word for word). |
| C-F5, O(N^2) session cache and growth by re-running | The cache keeps a hash index at the end of the buffer, rebuilt in one pass when the adapter grows it, so a lookup walks one short chain. A full cache answers 0xFFFFFFFD and the adapter grows only the cache, once per doubling. | test_cc_publication (refusal, hit, growth with every record still reachable), and the generated differential, which certifies every property twice through one session (24,238 cache hits in the last run). |
| C-F5, op 2 sentinel conflation | Op 2 is now serde_json::from_slice::<Certificate> followed by validate: a status word, 0 with `[obligation,steps]` or 1 with the error text, and the result word 0xFFFFFFFE where serde refuses the document. u32::MAX is only ever a request for space. | The `json_cases` vectors (accepted, padded, trailing garbage, envelope-shaped, unknown fields, wrong version, negative version, duplicate key, empty, `{`, `[]`, `null`, `{}`, lone surrogate, 200 brackets, truncated) and 1,000,000 generated certificate documents. |

### The steer's lessons

- R9: stage 6, above.
- R10: no serde in the adapter; see C-F5.
- R11: oracle/fuzz.rs runs in the check (stage 4), four seeded shards and
  at least 1,000,000 inputs on each entry: property certification,
  requires_discharged, certificate JSON and the private solver. The check
  fails below a million or on the first difference, and prints the seed.
- R12: Rust's debug overflow panics in the solver are results. K answers
  `[0xFFFFFFFE, message]` at the same point Rust panics and the adapter
  raises the same message. This needed Rust's evaluation order in four
  places (infer_bounds before the domain lookup, form_bounds stopping at
  the first failed variable, record_safe bounding operands in source
  order, the solver's budget ending before a later pivot is sorted).
  The vectors include each message. The workspace, cache and depth limits
  are refusals to retry, never answers.
- R13: stage 1, above.
- R2, R3: check.sh names no lane or absolute path. It takes LASER, K_PIN,
  RUST_TREE and CARGO_TARGET_DIR from the environment, exports
  CARGO_PROFILE_RELEASE_LTO=false and puts TMPDIR under CARGO_TARGET_DIR.
  Evidence records K_PIN and `rustc --version` from the run. The check
  fails when the compiler binary is not built from K_PIN. The scripts run
  on Python 3.9.

### Mutations

The audit's nine novel mutations are all refused now: cert-m1, m3 to m7
and m9 as before, cert-m2 by vector 105 and cert-m8 by vector 73.
`./check.sh kmutate` reruns kmutate on every implementation file; see
README.md.

After those fixes the kmutate driver was strengthened. Each mutant must
answer every vector at that vector's smallest workspace for each buffer
(oracle/workspace.txt; the gate regenerates it from the reference K and
fails if it differs), must answer or refuse one word below, and, when it
passes the vectors, must agree with Rust on 1,000 generated inputs per
entry from the gate's differential. A mutant that times out is rerun
once with a 15-minute limit. On compiler 335a4d45 with seed 1 and at
most 40 faults per file, 391 faults were sampled: 374 refused and 17
survived. Each survivor has an equivalence argument in
mutation-survivors.tsv, and the driver fails on any other survivor or
on an argument for a fault that no longer survives. To refuse the rest,
vectors 211 to 413 were added (200 seeded linear systems, two with u128
weights, a two-state program), with private tests test_cc_rehash_space
and test_cc_normal_weights.
