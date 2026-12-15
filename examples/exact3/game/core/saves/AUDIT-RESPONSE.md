# Saves audit response

Both reviews confirmed the seven [coverage rows](coverage.csv). The three
source files remain partial and the four test files remain replayed. The
numbers below refer to AUDIT.md first and AUDIT-2.md by its earlier
finding number where they overlap.

## 1. Python 3.9 on macOS

[replay.py](oracle/replay.py) checks the header field count explicitly
before using ordinary zip. Four- and six-field rows both raised ValueError
against the five-field schema. All Python files parsed under the Python
3.9 grammar. [check.sh](check.sh) and the separate Pilot build disable
Cargo release LTO for libraries passed to rustc. The new runs were on
Linux x86-64. I had no macOS or Python 3.9 runtime for direct validation.

## 2. A successful K header could be discarded

The original 40 early-return checks detected a skipped call or ignored
failure. They missed the reviewer's Q1 fault, which unwrapped success
then decoded the header again in Rust.

[identity.rs](oracle/identity.rs) now runs the same recorded inputs
through stock and integrated Sim::identity_of. After K succeeds the
[scratch binding](oracle/adapter/bypass.py) changes one of logic, content
or status. For each of the 70 headers the check predicts the public reply
including unchanged refusals. Each change affected exactly eight valid
headers. A scratch adapter that unwrapped K and used the original Rust
answer failed with `identity_of ignored K field` for logic. The corrected
adapter passed all three probes. The separate early-return checks remain.

## 3. Omitted resource byte, earlier finding 1

[The writer vector](oracle/limits.py) checks the complete length of 110,
the one-byte payload size at 81 and the false byte at 85 for omitted
resource 42. A different omitted id retains x and a column with id 42
retains y. The old replay accepted M8, which wrote 01 for false.
The new replay failed test_gc_saves_omitted_resource. The full command
seeds this edit as omitbyte.

## 4. Restore index overflow, earlier finding 2

[The restore test](oracle/plan_tests.lsrk) covers indexed actions 2, 5,
7 and 8. It checks the last in-range increment, exhaustion, the refusal
at u32::MAX with index preserved, and a non-indexed action. The prior
replay accepted both M5 and H. With the new vector M5 trapped on the
unchecked increment and H returned the wrong action after wrapping.
[The named mutations](oracle/seeds.py) include both edits.

## 5. Release build, earlier finding 3

[Report publication](oracle/adapter/report.rs) and [adoption](oracle/adapter/adoption.rs)
use RecordChange::visited only with debug assertions. Release passes
zero in the unused visit slot. The K classifier still ignores that slot.
[The adapter check](oracle/adapter/run.sh) runs
`cargo check --offline --locked --release -p exact-game-core` and verifies
a successful release artifact without debug assertions. The debug test
suites still compare the actual visit counts.

## 6. Dynamic byte comparisons, earlier finding 4

The four production sites now use the explicit length and byte loop in
[gc_saves_name](plan.lsrk). Capability names select validated ranges
before comparing. The metadata test also compares byte by byte. The
replay includes unequal lengths, embedded zeros, interior and final
differences, distinct equal-length names, repeated names and empty names.
No dynamic eq_at needle remains in the group's code.

## 7. Stale receipt, earlier finding 5

The [receipt checker](oracle/receipt.py) compares both pins, the rustc
version, joined source, binding, replay inputs, Lean counts, generated
results, named faults, assigned tests and adapter controls. Same-platform
runs must match the Rust suite totals. Native binary and linked Wasm
hashes remain in the [receipt](evidence.json) for provenance. They can
vary by linker and host. The compiler and Lean checker are hashed before
and after the run. Only the explicit refresh mode omits the comparison
with the prior receipt. All output goes to scratch. Independent changes
to the pin, native Lean count, named mutation count, Core pass count and
joined source digest each raised a receipt mismatch.

## Large frames and the remaining boundary

The later review inferred a disagreement at 2^32 bytes. I reproduced it
with [a sparse mapping](oracle/wide.rs). Rust returned the saved identity
and header while the prior adapter refused a length at offset zero. The
new header entry lends at most 28 bytes. Legacy input scratch grows to
the pending block's size on demand. When a whole frame exceeds one K
slice the adapter keeps the original segmented Rust reader, K header
and stock pending validation. The test compares v3 and v5 at 2^32 minus
one, exactly 2^32 and one more, plus a v5 allocator section of u32::MAX
bytes. It also checks a trailing byte at each size and inspects capsules.
No huge payload is populated. The single-slice limit remains explicit
in the partial save row.

## Additional work

The migration adapter now uses K resource slot resolution and the
existing Tree Data gd_sort to order migrated entries stably. Rust moves
the typed values in K's order. The test exercises duplicate ids, maximum
ids and a short scratch loan. Typed transformations, recursive shape
handling and live game providers remain outside the K claim.

The group has no STALE-BASE.tsv entry and no private base snapshot.
Its only vendored file, game/data/migration.lsrk, matches the integrated
Data source byte for byte. The lead supplies the shared base join.

## Mutation sweep

The initial sample also missed malformed entry counts, shape scratch
exhaustion, a short capability table, a corrupt capability payload and
three typed-hop cases. New tests cover each. The replay now distinguishes
a rename into an occupied id from a typed overwrite and rejects an
invalid mode or a phantom origin. All 40 samples in parse and all 40
in plan were rejected on rerun.

The [final run](mutation-audit.tsv) and the separate clean archive run
of `bash oracle/mutate.sh` agreed on every outcome across ten local
implementations and the vendored Data implementation. Of 440 mutations,
434 failed and six have [equivalence arguments](mutation-survivors.tsv).
The declaration file gave no candidates. No run timed out. The fast
mutation runner uses Pilot. The clean control also runs on native,
sanitized native and Pilot through `./check.sh`.

## Update 6 follow-up

The archived rerun below is the original response on Update 5. The
[current report](REPORT.md) covers the new compiler and K ownership.
K now binds capability payloads, checks computed initialisers, moves
migrated payloads in stable order and encodes adoption descriptions.
The adapter no longer caches labels. Five additional probes alter
successful K results and check the effect on public Rust calls.

## Reproduction on Update 5

On Linux x86-64, I extracted `git archive df76d39244` and ran
`env -u CARGO_TARGET_DIR -u LASER_CACHE_DIR ./check.sh` from the saves
directory with RUST_TREE pointing at the pinned reference. The command
exited zero with `Committed receipt matched`. The two receipts were
also byte-identical. All 51,205 archived regular files retained their
paths and SHA-256 hashes. The [report](REPORT.md) lists the full counts
and remaining limits.
