# Response to the contract-certify audit

The audit (AUDIT.md, reviewer neon, laser f871cbfb9, compiler 2f0700f0)
refuted the port. Every finding below is fixed or, where Rust still does
work, the coverage row says so. The fixes were rechecked on compiler
9d7587d8 (update 4), after merging origin/port/exact3, and the whole
check rerun on 91ed8193 and again on 335a4d45, the pins rolled out during
that work. The independent
re-audit is still to come; nothing here is a review of my own work.

Vector numbers are zero-based lines of oracle/vectors.txt.

## Findings and checks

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

## The steer's lessons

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

## Mutations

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
