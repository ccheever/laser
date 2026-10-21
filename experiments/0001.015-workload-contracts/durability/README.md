# Immutable-object publication surrogate

[confirmed] ccheever authorized the workload experiments on 2026-10-20, as
recorded in [the experiment plan](../PLAN.md). [inferred] This small Python
contract harness tests a proposed storage-library boundary; it implements no
Laser language, checker, production store, or application-compatible format.
It follows [LLP 0001.014 §2.2](../../../llp/0001.014-version-control-workloads.rfc.md#22-durable-publication-errors-and-repository-lifetime)
and [LLP 0001.009 §2.3](../../../llp/0001.009-sqlite-and-embedded-databases.rfc.md#23-storage-capabilities-below-the-transaction-boundary).

Run with Python 3.12+ on a POSIX host supporting `flock`, hard links, atomic
same-directory replacement, and file/directory `fsync`:

```sh
cd experiments/0001.015-workload-contracts/durability
python3 run.py --output raw.json
```

No packages, compilation, network, services, or device changes are needed. The
runner creates one unique temporary directory, creates tiny fixtures beneath
it, and removes it. Each launched child PID and exact command appears in JSON;
only these children can be killed. Pipes select named barriers without sleeps.
Each child response/wait is bounded to ten seconds, with cleanup killing and
reaping still-running recorded children if the run raises. Wall-clock time is
only a deadlock safety bound and descriptive output, never a correctness oracle.
Exit status is nonzero for candidate failures or an undetected negative control.
The runner launches 41 children; fixtures are tiny (tens of KB retained, with
well below 10 MB total writes). The root experiment supervisor runs lanes
sequentially and records its separate outer timeout.

`store.py` is the actual adapter and independent recovery consumer. `model.py`
is a separate storage state machine. `run.py` controls real children and records
observations. Source hashes, Python/platform, load, CPU count, filesystem mount
information when `/proc/self/mountinfo` is available, child exit statuses, and
elapsed time are in `raw.json`. These are observations of the run's machine,
not throughput or Laser performance claims. Raw output is generated evidence.

## Format and actual protocol

Every root contains a format version, revision, stable operation IDs and their
SHA-256 object identities, plus a checksum of canonical manifest fields. The
operation history remains in the root, permitting retry after later publications.
Each object contains a fixed tiny payload; initial `base` remains reachable.
Root and object checksum checks detect corruption; they provide no authentication.
The reader has its own schema/hash/closure checks and accepts a name-to-bytes
reader. It does not invoke publication or reconstruct the writer's decisions.

Publication holds an advisory exclusive `flock` on a stable lock file from
reading the current root through acknowledging the new root. All writers in
this experiment cooperate with this lock. An existing operation ID with the
same payload re-synchronizes the root and directory and returns the existing
revision; a different payload conflicts. Otherwise, the expected revision must
match under the lock. The writer performs these named stages:

1. `object_write`: write a unique temporary object's complete bytes.
2. `object_sync`: file `fsync`.
3. `object_link`: hard link to the immutable content-derived name; an existing
   matching object is checked and synchronized instead of overwritten.
4. `object_dirsync`: directory `fsync` before the new object is made reachable.
5. `root_temp_write`: write a new manifest to a unique temporary file.
6. `root_temp_sync`: file `fsync` of that manifest.
7. `root_replace`: atomic replacement of `root` in the same directory.
8. `root_dirsync`: directory `fsync` of the root name.
9. `ack`: prepare the successful reply after both data and namespace syncs.

Before attempting root replacement, an injected error/cancel returns
`NotPublished`; after entering replacement, it returns `OutcomeUnknown` until
a successful reply. `Durable` is conditional on the declared adapter contract.
A failed synchronization does not justify reporting rollback. Query/retry by
operation ID resolves uncertainty while retaining idempotence.

Killing a child at `ack` deliberately loses the reply after the sync calls.
**Every caller receiving no reply must treat the result as unknown.** The JSON
`harness_observed_publication` records what this harness knows from its selected
barrier; it is not knowledge available to a remote caller. Retrying the stable
operation ID must leave exactly one record and revision increment.

## Scenario matrix

| Scenario | Real adapter observation / required result |
|---|---|
| Parent kills at each of 9 named stages | Independent reader recovers the expected visible old/new root and validates complete closure; retry publishes exactly once |
| Error and cancellation at each stage (18 cases) | Explicit `NotPublished`/`OutcomeUnknown` result agrees with publication boundary; recovery/retry remains valid |
| Synthetic fsync error return before/after effect at each of 4 sync calls (8 cases) | Failures before root replacement report non-publication; failures of root directory sync report unknown; retry resolves |
| Writes limited to 3 bytes per actual `os.write` | Writer loops to complete both object and manifest, then recovery accepts |
| Ordinary successful reply | `Durable`, valid root, one revision increment |
| Same ID retried after later publication; same ID with different input | No duplicate historical operation; different input conflicts |
| Two expected-revision-1 writers with `flock` | First succeeds, second conflicts, acknowledged operation remains |
| Same race with lock deliberately removed | Both pass the revision check before either publishes; both reply success but final root loses the first operation; oracle detects this counterexample |
| Malformed manifest, missing/corrupt object, duplicate operation, wrong manifest checksum | Reader explicitly refuses each fixture |

The fsync error-return tests wrap calls in the child: "before" raises without
calling `fsync`; "after" calls the real successful `fsync` and then raises. This
exercises both error-return effect possibilities in the API. It does **not**
force a real kernel/device flush failure. Other boundary errors occur after the
named successful syscall and before the following stage. No actual power cut
occurs: process death preserves the running OS's caches and cannot establish
physical persistence or ext4 power-loss behavior.

## Separate bounded power-loss model

`ordered-file-and-directory-sync-v1` tracks inode bytes and directory names in
separate volatile and synchronized maps. The model manually specifies protocol
transitions; it does not call `publish`, intercept real OS caches, or reuse the
adapter's write/rename functions. Model manifests also use a separate encoder.
Recovery reads only resulting byte images through the independent consumer.

The named assumptions are:

- A successful file sync makes previously written inode bytes survive.
- A successful directory sync makes completed entries in that directory survive.
- Root replacement recovers atomically as the previous or new name binding.
- Dirty new inode contents can be the synchronized empty value, the full value,
  or the first half of the new value. This finite representative tear set is
  deliberately bounded; it is not exhaustive over every sector/byte pattern.
- Each dirty directory entry independently keeps its previous or new binding.
  Entries pointing to synchronized bytes remain valid even when unrelated
  temporary names disappear. Temporary names are outside the reachable image.
- There is one host, cooperating publication authority, no deletion of reachable
  objects, and no corruption beyond these losses/tears. Hardware does not lie
  about a successful sync; persisted data does not spontaneously change.

At every named stage, the model enumerates the Cartesian product of permitted
dirty-byte and dirty-entry choices. Its oracle requires all recovered roots to
parse, pass manifest/object hashes, and retain `base`; every acknowledged
operation must survive; a reported `NotPublished` operation must be absent.
An interrupted unacknowledged replacement may be present or absent. Counts and
one replayable witness per failing stage appear in JSON, including selected
inode byte lengths and old/new entry bindings.

Matched mutation controls remove the object file sync, acknowledge immediately
after root replacement, or report rollback after an uncertain replacement.
Each must produce a counterexample under the same finite storage assumptions.
The fourth control, racy conditional publication, runs against the real adapter
and controlled interleaving above. Controls validate these oracles' sensitivity;
they do not prove the candidate or the realism of the persistence assumptions.

## Limits

[inferred] A passing run supports this tiny protocol under this named finite
model, plus the actual observations reported separately. The model does not
validate a particular filesystem's implementation, device cache behavior,
flush promises, mount configuration, reorderings outside the assumptions,
root-replacement tearing beyond old/new, or real failed synchronization effects.
Process interruption does not stand in for modeled power loss.

There is no remote object store, distributed lock/partition, live backup source,
compression, authentication, OOM campaign, format migration, garbage collection,
old-reader reclamation, hostile symlink defense, or multiple independent lock
authorities. The bounded root retains the entire tiny operation history; this
is not a scalable deduplication ledger. The temporary sandbox's parent directory
is outside the recovery image; the experiment does not claim recovery of a
newly created repository directory after host power loss. There is no comparison
against restic, Ceph, OpenZFS, a Go implementation, or Laser-generated code.
