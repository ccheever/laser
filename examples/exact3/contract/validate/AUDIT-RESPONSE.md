# Response to the contract-validate audit

## Third audit (reviewer opus, laser 549c1a092f, compiler 335a4d45)

The audit rated validate VERIFIED WITH GAPS. It found no wrong result:
31 edge cases, 1,000,192 generated plans and all 389 vectors matched.
Every finding of the second audit was closed. Five of its six
mutations were refused. It noted three things: the survivor A5, the
quadratic DagArena adapter (G2), and later check stages it could not
see finish on its host. Vector numbers are zero-based lines of
oracle/vectors.txt.

| Finding | Change | Check that covers it now |
|---|---|---|
| G2, DagArena quadratic through the adapter (each call copied the image; vl_node walked a list) | The arena stays in the adapter's loan between calls. vl_resume copies only the request's own words behind the arena, keeps the header in the loan's top 80 words while it runs, and on a refusal unlinks the nodes the call pushed and restores the header. A node is found through an ID index that doubles when full. The intern table doubles plus one past two nodes a bucket, and each node keeps its hash so a rehash reads no children. 16,000 `mk` calls take 0.012 to 0.027 s, where the audit measured 1.093 s. Time per node stays flat up to 256,000 nodes (research.md, oracle/dag_growth.txt). | test_vl_resume, test_vl_rehash, test_vl_resume_rehash, test_vl_resume_guards, test_vl_unlink; the public comparison (every DagArena vector through the adapter); the 389 earlier vectors unchanged. |
| A5 (`n>vl_len(...)` to `n>vl_len(...)+1` in vl_pop_n) survived the vectors | None needed in K. One item short, the loop's last pop raises the same `underflow`, so the answer text cannot tell them apart. The mutant allocates n+1 words before failing, though, and the pinned smallest workspace can tell. | Vectors 389 to 396: a List over a full stack and over one short, n=2 and n=1000, both sharing modes. Run through oracle/mutate.py, A5 fails test_vl_vm_guards. With that test set aside, it fails vector 391 (n=2, one short) at its pinned 601-word minimum. |
| Later stages unobserved | The whole check reran on compiler 3214567e (update 7). | evidence.json; see below. |

coverage.csv now gives each file's physical line count (`wc -l`; every
file ends with a newline). The audit noted that all seven counts were
one too high.

### Checks on 3214567e

The run recorded in evidence.json is at the merge of origin/port/exact3
aa4e82d684 (base copies equal snapshot 007, the new newest). The check
exited 1 only at the dependent suite. There the adapter and
stock both report 114 passed, 6 failed, 16 ignored, with the same
failures. All other results:

- Lean certified 1,194 of 2,395 sites on each target.
- All 399 vectors matched in Wasm, in native code and at each vector's
  smallest workspace.
- `laser test` passed 424/424 with the private tests, across Native -O3,
  ASan/UBSan and Pilot.
- The seeded mutations were refused, 36/36.
- The generated differential compared 1,000,448 plans in four shards
  (399,266 of them Rust panics) with 0 differences.
- The public comparison matched 399/399 vectors through the adapter.
- With K skipped, the crate test fails and every request op differs.

One harness fault surfaced on the way and is fixed. The check's
`laser test` stage failed on vector 394: the generated test sized h
from the request length (16,384 words), but that vector needs 17,000.
Each test now gets at least the vector's pinned minimum.

Update 7 changed how `laser test` reports. check.py now requires
`--json` with `ok` true, no entry errors, one complete entry and every
expected test passed (`--native-timeout-ms 3600000`).

### Mutations on 3214567e

The rewrite changed arena.lsrk, dag.lsrk, the private tests, the
vectors and the minima, so kmutate swept every file again (seed 1, at
most 40 faults per file), not only the two edited ones. The first
sweep found 17 survivors in 328 faults. Thirteen were new, eleven of
them in vl_resume's guards and rollback. Two additions refused nine of
the thirteen:

- test_vl_resume_guards and test_vl_unlink, which put each guard on
  both sides, retry a node refused after its push, and unlink a node
  that is not its chain's head;
- vectors 397 and 398, unshared Lists of 4,294 and 4,295 children of
  weight 1,000,000, on each side of u32 overflow without the weight
  cap.

The second sweep: 328 faults, 320 refused, 8 survivors.

- Four survivors keep their earlier explanations (vm.lsrk:54,
  compare.lsrk:16, store.lsrk:59, store.lsrk:150).
- Four are new and explained: arena.lsrk:44 and 134 (refusal latches
  that line 137 repeats), 136 (detail text a panic answer overwrites)
  and 161 (`base<80` made `base<=80`, which a later clause refuses).
- The four arena explanations of the 335a4d45 run (lines 93, 104, 112
  and 131) were dropped: those lines moved, and seed 1 now samples
  other faults.

The second sweep's driver exited 1 only because the new explanations
were written after it ran. A third sweep then ran with oracle/mutate.py
strengthened for certify: each loan is now also probed at half its
minimum and at zero, where a mutant must answer correctly or refuse
without a trap. It gave the same 328 faults, 320 refused and 8
explained survivors, and the driver passed. oracle/kmutate holds that
sweep.

## Second audit

The second audit (reviewer neon, laser f871cbfb9, compiler 2f0700f0)
refuted the port. Every finding below is fixed and has a check that fails
without the fix. The fixes were rechecked on compiler 9d7587d8 (update 4),
after merging origin/port/exact3, and the whole check rerun on 91ed8193
and again on 335a4d45, the pins rolled out during that work. The independent re-audit is still to
come; nothing here is a review of my own work.

Vector numbers are zero-based lines of oracle/vectors.txt. Each audit
reproducer was added as a vector and seen to fail before the fix
(commit 9ef3dee07 holds the 25 reproductions, d2f9eea4e and 5b2050013
the fixes).

### Findings and checks

| Finding | Change | Check that covers it now |
|---|---|---|
| V-F1, unconstructed NodeIds in structurally_equal, mk_ternary, merge_writes | K keeps public 64-bit IDs and resolves a child only when Rust reads it (vl_find, vl_live). Writes, effects and returns are compared by ID; a stub is only dereferenced where Rust indexes its tables, and then panics with Rust's text. | harvest `arena_edges` (E01 to E10 in both sharing modes and the boundaries around them) and `dag_vectors`; the public comparison. |
| V-F2, 64-bit IDs truncated, `created` past u32 | IDs travel as (lo, hi) word pairs through the arena, the operands and every result row; `created` is 64-bit with Rust's add-overflow panic. | `arena_edges` (`1<<32`, `far | 5`, `created` at u32::MAX + 1 and at usize::MAX). |
| V-F3, StrId and RecordId read without a pool check | Names are resolved while decoding and record types while executing, with the pool's own panic text (`string id X of N`); slot, derive, resource and mutation names, slot types, an action's name and write set and every body's code range are resolved in K in the order PlanIdx reads them, with Rust's index and slice panics. | harvest `pool_vectors` (the audit's reproducer first), `table_vectors`; the generated differential below, whose last run compared 1,000,448 plans including 399,266 Rust panics with no difference. |
| V-F4, val-m6 (pop_n order reversed) | Programs from the real compiler with calls, commands and lists of two to nine operands. | Vectors 150, 152, 200 to 202, 204 to 206 and 208 refuse val-m6. |
| V-F4, val-m8 (wrapping hash made checked) | A list long enough for the intern hash to wrap. | Vectors 200 and 201 refuse val-m8. |
| V-F5, the check accepted an adapter that never calls K (R9) | check.py stage 6 rebuilds the binding so it answers an empty report without calling K and fails unless the crate test or the public comparison differ from Rust for every request op. An adapter replaced by stock Rust also fails it, since poisoning K then changes nothing. | evidence.json `rungs.3.k_skipped`. |
| V-F6, base 002 text and a private number fork | Vendored base refreshed to snapshot 006; the private syntax/number.lsrk is gone (the published lexer and base number agree). Syntax text and type display refreshed from their owner, which now uses base radix. check.py stage 1 compares every vendored file with its owner and every base file with the newest snapshot and fails otherwise. | evidence.json `rungs.1.vendored`. |

### The steer's lessons

- R9: stage 6, above.
- R10: the adapter has no serde; it reads K's words into the public types.
- R11: oracle/fuzz.rs runs in the check (stage 4). It composes components
  from the grammar the validator reads (states, derives, lists, ternaries,
  arithmetic, string methods, templates, actions with parameters, lets,
  branches and commands), compiles them with the real Contract compiler,
  then runs each plan unchanged and with one to three corruptions (bits,
  opcodes, raw bytes, u32 operands at pool boundaries, swaps, inserts,
  removals, truncated string and type pools, write sets, write slots, body
  ranges, swapped bodies, slot names and types) in both modes, and the
  report selections. Four seeded shards, at least 1,000,000 plans; the
  check fails below that or at the first difference.
- R12: Rust's panics (index, pool, slice, overflow) are results with
  their text; workspace limits are refusals to retry.
- R13: stage 1, above.
- R2, R3: check.sh names no lane or absolute path. It takes LASER, K_PIN,
  RUST_TREE and CARGO_TARGET_DIR from the environment, exports
  CARGO_PROFILE_RELEASE_LTO=false and puts TMPDIR under CARGO_TARGET_DIR.
  Evidence records K_PIN and `rustc --version` from the run. The scripts
  run on Python 3.9.

### Mutations

The audit's nine novel mutations are all refused now: val-m1 to m5, m7 and
m9 as before, val-m6 and val-m8 by the vectors above. `./check.sh kmutate`
reruns kmutate on every implementation file; see README.md.

After those fixes the kmutate driver was strengthened. Each mutant must
answer every vector at that vector's smallest workspace for each buffer
(oracle/workspace.txt; the gate regenerates it from the reference K and
fails if it differs), must answer or refuse one word below, and, when it
passes the vectors, must agree with Rust on 20,000 generated plans from
the gate's differential. A mutant that times out is rerun once with a
15-minute limit. On compiler 335a4d45 with seed 1 and at most 40 faults
per file, 328 faults were sampled: 320 refused and 8 survived. Each
survivor has an equivalence argument in mutation-survivors.tsv, and the
driver fails on any other survivor or on an argument for a fault that no
longer survives. To refuse the rest, vectors 384 to 388 were added and
private tests test_vl_load_rejects, test_vl_panic_after_refusal,
test_vl_set_order, test_vl_declared_refusal and
test_vl_refs_empty_refusal; the dead vl_less was removed.
