# Response to the independent session/web audit

The reviewer found two gaps in the evidence and an omission in the
description of a partial file. The reviewer reported no Rust/K mismatch
in 2,000,225 additional comparisons. Those runs belong to the audit.
[evidence.json](evidence.json) records the separate local rerun.

## F1 — Does the adapter use the receipt result?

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

## F2 — Does the check run the mutations?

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

The default check separately applies all twelve reviewer changes.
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

## F3 — Who formats lookup failures?

[coverage.csv](coverage.csv) keeps lib.rs partial and names the
malformed-manifest detail supplied by Rust serde_json. K classifies the
manifest, chooses the next operation and writes the refusal including the
text around a dynamic detail. The Rust driver supplies the serde error
or OS error string. The native trace compares the complete result to
Rust. The K replay checks the classification and formatting separately.

## Scope after the audit

The checkout uses environment paths and Cargo's artifact messages. A
separate `./check.sh k-only` run with no available Rust tree verifies the
committed K and vendored dependencies. No session/web copy was on the
stale base list. The check also verifies the imported Forma sources.

The inverse path now parses Forma and resolves the restored author value
in K. Eighteen fixed cases and a million generated cases compare this
operation to Rust. Rust supplies the role vocabulary and compiles and
publishes checked plans. The complete session codecs also remain in
Rust. The browser and dependent suites still require filesystem and
network access outside the lane's permissions. Neither partial file
advances to complete, and no file advances to rung 3.

## Local result

At K 91ed8193 and Exact3 fa6a2bcc, all 378 vectors and 280 native
trace rows matched. Changing K's receipt bytes changed 18 rows. The
discarding control was detected. All 32 tests passed in four modes.
The suite rejected 49 named faults. Fresh sampling of the ten files
rejected 395 of 400 changes with no timeouts. The five survivors and
the two separately tested reviewer equivalents have individual reasons
in the table. Six original unit tests passed and three failed as
expected when K was bypassed. [Research notes](research.md) give the
generator counts, benchmark and limits of the run.
