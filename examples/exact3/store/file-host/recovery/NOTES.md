# Head selection and reopen

The slot scan protects the first, durable and retained heads. It picks
the first vacancy or the lowest generation with stable tie-breaking.
Slot 4 denotes no slot. The checked generation step reserves the
all-ones result for StorageFull. A sync can reuse its former durable
slot as witness only if it is outside the anchor. K compares durable
coverage against the current root and both named ends.

K derives certification ends for shared and separate logs, clamps
the newer head by the chain, accepts only the named zero-tailed
chain without a cut, checks space for a deferred floor and chooses
which copy to resume. A clean chain needs no resume. A retry cannot
re-admit the same covered group.

The K publication controller first requests the root's ends for a
write or sync. Resolution uses the decoded head and its layout. A lone
class member stays in place while a spare receives its copy. A pair
requires room for both generations before the first write. The first
successful write updates the slot array, then the barrier authorizes
the durable replacement. A failed witness preserves that replacement.
A failed restatement restores the pending class for retry.

| Request | Effect |
|---|---|
| 0, 1 | Finish or propagate the outstanding error |
| 2, 3 | Refuse generation exhaustion or an unresolved class |
| 4, 5 | Restore the class before reporting exhaustion or the failed effect |
| 6 | Ask the volume for the synced log ends |
| 7, 8, 12 | Put an ordinary head, a flagged head or a flagged copy of the class |
| 9 | Publish the first write and request the barrier |
| 10 | Advance the durable slot and put the witness |
| 11 | Publish the completed final write |

The adapter loans a web Slot, the hydrated layout and the four live
volume slots. It still materializes the fields sent to the codec and
holds the Resolution object across calls. Rust owns the file effects,
error payloads, lease and log maps, directory sweep and physical repair.
The source file remains partial.

The separate comparison in oracle/volume.rs compiles one host with the
original heads.rs and a second with the exact replacement. A seeded
case compares both attempts, including the error kind and text, ordered
requests, offsets, slot contents, durable index, saved layout, protection
and generation. A cut can fail the ends lookup, either put or the barrier.
The second attempt has no injected failures. The scalar oracle obtains
the next request from the original trace at each reachable prefix.

## Checks

Run `./check.sh` in this directory. The shared runner records the Rust
fragments in oracle/adapter/cases.py, replaces them in a scratch copy,
and checks the file-host and SQLite suites. Read coverage.csv for the
scope of each claim. The other groups retain their Rust implementations
during this check.

* Lean approved 4 sites and retained 2 checks.
* All three arms replayed 1,392 fixed and seeded vectors and 180 distinct observations.
* The generated comparison used one million histories.
* The check rejected 53 targeted changes and 13 skipped calls.
* The independent kmutate sweep rejected 116 of 120 changes.
* File-host passed 1007 tests and SQLite passed 56.
  Together they skipped 124 by default.

## For the lead

No change to the frozen shared declarations.
