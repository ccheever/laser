# Session web audit response

## Follow-up at aa4e82d684

The reviewer found two evidence gaps. The complete and replayed rows
stand. All 13 coverage paths retain their prior status and rung.

### F1 — Shared source drift

The first integrated build reproduced
`AssertionError: vendor/shared/source_index.lsrk`. The copy now matches
session/shared/source_index.lsrk including the public ses_component
declaration. [The dependency checks](oracle/deps.py) still require byte
equality. All six base files match snapshot 007. The joined source,
including the new wide-text operations, hashes to
`0fa3489701391ebbfc41ceec6e275b327a18be45c85d9ac7093d55a6889d2816`.

### F2 — Incomplete mutation inputs

Removed the opt-in prior-compiler shortcut. The old samples lacked a
complete input manifest. The shared K text, test bodies and runner also
changed. I sampled all thirteen implementation files on 3214567e,
including the ten formerly carried from 335a4d45. [The audit](oracle/audit.py)
pins each receipt to the implementation and to the complete manifest in
[the cache](oracle/sweep-cache.json). It covers the compiler, vectors,
generated and vendored dependencies, test sources, rendered K and the
scripts the sample uses. [Nine invalidation probes](oracle/cache_test.py)
exercise the former gaps. A subsequent check verifies those inputs
before reusing any sample.

Each kmutate invocation used --fast, two workers, seed 1 and at most
40 changes. The Wasm stage rejected 495 faults. The complete replay
rejected 16 more. Nine of 520 changes preserved the output. Their
arguments are in [mutation-survivors.tsv](mutation-survivors.tsv).
There were no timeouts.

### Large change ranges

With the loan limit reduced to three bytes the old adapter panicked with
`OverflowTrap` on the first [window fixture](oracle/wide_cases.rs).
[SwChange](change.lsrk) now retains 64-bit cursors in K. The driver lends
bounded windows even where a UTF-8 character straddles a window. K
finds the shared prefix and suffix and computes old byte positions with
the release build's wrapping arithmetic. The native comparator uses
unmodified BuildInput::changed for ordinary pairs. The 4 GiB boundary
test repeats a one-MiB buffer and checks the expected range analytically.
It does not allocate two multi-gigabyte Rust strings.

### Independent probes

[The named faults](oracle/mutations.py) include the 82 original changes,
the 16 follow-up mutations and two new window checks. Each starts with
the affected Wasm tests. A survivor runs the three-arm replay.
[The adapter probe](oracle/adapter/elide.py) enumerates every public
entry of the build adapter and exercises Rust substitution independently.
The tiny-window control must match the stock trace before either
request is skipped. The original per-field probes still run.

### Completed rerun

On compiler 3214567e and Rust 1.100.1, the full check passed all 392
vectors, 294 adapted rows and 41 K tests in each of four modes. All 100
named faults failed on the targeted replays. Both reviewer equivalences
passed. All 16 adapter result probes and 30 record-field probes detected
their changes. All eight Rust substitutions were caught. Six linked
units passed and three bypassed units failed as expected. No browser
or Studio board suite ran. Lean approved 1,175 sites and retained 830
checks. The isolated K build passed without a Rust tree.

### Follow-up on the partial receiver

The production adapter now uses the validated bytes and K fields for
control replies and three unit answers. The first clean checkout found
a compile error in the original carrier probe, which expects Web::read
to return a JSON value. Its test-only projection now uses the same
byte reader as the production calls. No Rust tests changed.

A fresh local sparse checkout of e8c635a23c passed the isolated K build,
full check and benchmark. The [receiver comparison](oracle/fuzz_payload.rs)
ran one million generated reads with the generic decoder disabled,
including 53,600 unit answers. The check validated all 13 sample receipts
and nine cache invalidation cases. The complete results above held.
The [coverage row](coverage.csv) still names the remaining host codecs.

## Previous review of the integration branch

The reviewer confirmed the coverage table and found no difference on
3,600,903 additional comparisons. The reviewer interrupted the run at
mutation sampling. The results below come from the lane's own rerun.

### F1 — The integrated checkout failed before compilation

I reproduced `AssertionError: vendor/host/stage.lsrk` after merging
b6a8643bd. The reviewer encountered lib.lsrk first. Four host files
differed. I copied build, launch, lib and stage from session/host
unchanged. The join immediately after that refresh had the same SHA-256
as the preceding run. Later edits to session and restore changed it.

[The default check](oracle/check.py) compares every host copy with
the integrated source and records its digest in
`rung1.vendor_host_sha256`. The six base files match snapshot 006.
The Forma and Sources checks still compare the vendored files byte for
byte. I tested a clean local clone including the integration merge with
the lane variable unset. K-only verification used a nonexistent Rust
tree and disposable output directories.

### F2 — The old probes skipped the entire build projection

[The record harness](oracle/adapter/record_probe.rs) uses the adapter
from the actual overlay. It calls sw_build and changes one returned
field during one invocation. [The checker](oracle/adapter/records.py)
first compares the nine unperturbed records to the stock Rust harness.
It then changes each current key, each present previous key and each
individual step status, including both reopened and ordinary edits.
The entire target record must match the predicted change. All earlier
records must stay unchanged.

The two scratch adapters from the report still call K. One rotates the
keys in Rust and one computes the step statuses in Rust. Each must match
stock before perturbation and ignore exactly the targeted output when
perturbed. A compiler failure, trap or unrelated record difference fails
the check. The 17 key probes and 13 status probes and the corresponding
negative controls are recorded in `rung2.record_probes`. The receipt
byte probe and the original call omissions also remain active.

### F3 — The digest path and pending value lacked tests

I applied a11 and b8 separately before adding vectors. Both passed all
32 original tests. Both now fail test_sw_lookup on native O3, native
ASan/UBSan and Pilot.

* **a11** accepted a digest below a child object or an array element.
  [The Rust fixtures](oracle/lookup.rs) require direct membership at the
  browser object. A valid direct digest also survives a deeper sibling.
* **b8** let a subsequent string satisfy an earlier digest field.
  Null or false followed by a 64-byte string under another name must
  fail. A valid digest followed by another string retains its own bytes.
  The fixture installs a helper only for the correct digest, so selecting
  the other string changes the native result too.

All eight new fixtures enter the committed replay. The check injects
all 26 changes from the follow-up review as named faults. The original
million byte-edited manifests remain. A second seeded million in
[fuzz_extra.rs](oracle/fuzz_extra.rs) varies nesting, siblings, duplicate
keys, escaping, truncation and value types. It compares the status and
every successful pin byte with serde_json and the Rust lookup rule.

### Update 6 and coverage

The K SwSession record now holds offer identity, revisions, open state
and replay state. The host lends the record to sw_advance and reads
the resulting fields. The inverse path uses a committed K role table.
The check compares all 750 bytes to the pinned reference, replays six
role cases and rejects omission of the vocabulary. The host still
supplies the external replay closure, checked plans, message codecs,
OS handles and publication. The two production rows stay partial.
See [coverage](coverage.csv) and [the study](research.md).

### Clean-clone result at compiler 335a4d45

All 392 reference vectors matched, including 294 native trace rows.
All 33 tests passed on the four targets. All 76 named faults were
rejected, including the 26 from this review. Fresh sampling rejected
394 of 400 changes with zero timeouts. Six are equivalent, as explained
in [the survivor table](mutation-survivors.tsv). The first review's two
equivalent changes were tested separately. All 30 individual build
field probes and both fallback controls passed. Six linked Rust tests
passed and three failed when K was bypassed. The full browser and Studio
suites remain unrun.

## First review at compiler 91ed8193

The reviewer found two gaps in the evidence and an omission in the
description of a partial file. The reviewer reported no Rust/K mismatch
in 2,000,225 additional comparisons. Those runs belong to the audit.
[evidence.json](evidence.json) now records the latest local rerun.

### F1 — Does the adapter use the receipt result?

I reproduced the false positive with a scratch adapter that calls K,
discards its answer and returns the original Rust key. Both that adapter
and the real one changed 15 rows when the old probe forced an early
return in the driver. The probe had changed the code under test before
it could consume the answer.

[receipt_probe.rs](oracle/adapter/receipt_probe.rs) now calls the real
ABI and alters the first returned byte, preserving the signed length.
The real adapter must expose this change for every direct key observation,
including a valid mixed-case key, a 63-byte key and null. This tests the
success and error buffers. Nine other probes omit individual calls.

[elide.py](oracle/adapter/elide.py) then compiles the reviewer's fault
using the original Rust build module in scratch. The required failure is
`receipt: adapter ignored the changed K result`. A compile error, a crash
or a different assertion fails the check. See
`rung2.elision_differing_rows.receipt` for the affected rows and
`discarded_answer_detected`.

### F2 — Does the check run the mutations?

The default `./check.sh` and the standalone `./check.sh audit` now run
[kmutate](oracle/audit.py) on each top-level implementation file. Each
sample uses seed 1, four workers and 40 mutations. Each worker rejoins
its own source copy with the vendored declarations, generates K checks
from the committed Rust vectors and runs the three laser test arms with
the capacity, invariant and boundary tests. The normal check first
compares the vectors with a fresh Rust harvest.

There are no committed sample logs. The runner deletes an old scratch
log before each invocation. It checks the exit status, sample size, file
and source lines, and matches every survivor to the exact change and
reason in [mutation-survivors.tsv](mutation-survivors.tsv). The evidence
records commands, source hashes, counts and surviving changes under
`mutation_audit.fresh_samples`.

The default check separately applies all twelve first-round changes.
The ten observable faults must each fail at least one test.

| Reviewer changes | What detects the fault |
|---|---|
| m1, m2, m3 | Hex keys ending at F and 9 and nonhex refusals |
| m4, m5, m6 | Exact key space, zero-time relaunch and the page step name |
| m7 | Relaunch with a previous publication key |
| m9, m10 | Port 65535 and a session ID containing # |
| m12 | A 63-byte destination with a valid 64-byte key |

Two changes preserve the result. Both must still pass the full three-arm
replay and appear in `rung2.equivalent_review_faults`.

* **m8** changes equality to a lower bound. The unquote destination is
  64 bytes. The scalar writer refuses a scalar that would cross its end,
  so a successful count cannot exceed 64. The tests cover decoded lengths
  63, 64 and 65 with plain and escaped text, and lengths 128 and 4096.
* **m11** changes checked subtraction to wrapping subtraction. The only
  operand at this site is the length of SW_NO_KEY, 69 bytes at this pin.
  Both expressions produce -69. Refusal bytes, exact capacity and a
  short buffer are tested separately.

### F3 — Who formats lookup failures?

[coverage.csv](coverage.csv) keeps lib.rs partial and names the
malformed-manifest detail supplied by Rust serde_json. K classifies the
manifest, chooses the next operation and writes the refusal including the
text around a dynamic detail. The Rust driver supplies the serde error
or OS error string. The native trace compares the complete result to
Rust. The K replay checks the classification and formatting separately.

### Scope after the audit

The checkout uses environment paths and Cargo's artifact messages. A
separate `./check.sh k-only` run with no available Rust tree verifies the
committed K and vendored dependencies. No session/web copy was on the
stale base list. The check also verifies the imported Forma sources.

The inverse path now parses Forma and resolves the restored author value
in K. Eighteen fixed cases and a million generated cases compare this
operation to Rust. At that revision Rust supplied the role vocabulary and compiled and
published checked plans. The complete session codecs also remain in
Rust. The browser and dependent suites still require filesystem and
network access outside the lane's permissions. Neither partial file
advances to complete, and no file advances to rung 3.

### Local result

At K 91ed8193 and Exact3 fa6a2bcc, all 378 vectors and 280 native
trace rows matched. Changing K's receipt bytes changed 18 rows. The
discarding control was detected. All 32 tests passed in four modes.
The suite rejected 49 named faults. Fresh sampling of the ten files
rejected 395 of 400 changes with no timeouts. The five survivors and
the two separately tested reviewer equivalents have individual reasons
in the table. Six original unit tests passed and three failed as
expected when K was bypassed. [Research notes](research.md) give the
generator counts, benchmark and limits of the run.
