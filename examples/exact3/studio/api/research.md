# Port study

See [the audit response](AUDIT-RESPONSE.md) and the final section for
the current implementation. Earlier measurements and samples below
refer to the snapshots at c40c82a9d and its predecessors.

## Earlier checkpoints

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The record and variant table uses a local Applied mapping and unchanged
text, number and JSON from base 002. A 96-word stack tracks collection
positions and the next field. Fields are searched again to handle arbitrary
input order without a heap tree. The K boundary uses canonical documents,
so Rust derives in the bridge convert only the caller's public field types.
The Studio implementer still owns the result of a call. UTF-8 strings and
JSON escapes share base validation and output.

53 cases passed on three arms and Wasm. Seven mutations failed. Lean
approved 526 sites with 359 residual. No Rust tests exist for this crate.
The one exact-session-api test passed but checks only a reply limit.
An extra session client exercised an operation, an error and display.
Rebuilding all vectors over the bridge returned identical results. This
does not establish parity for other serializer formats, all malformed
inputs or diagnostic text. The first scratch build failed with
"cannot update the lock file" when adding a dev dependency. Hosting
the oracle in session/api kept its graph unchanged. A preliminary adapter
build without the generated declarations failed with E0433 and E0425.
The runner now supplies them before building.

For 50,000 serializations per pair K took 6.64–7.59 ms and Rust 2.39–3.01 ms.
The peak 2,280 KiB is joint RSS. Output equality and allocation are included,
while session traffic and double marshaling in the bridge are excluded.
Keep shipping Rust. No language change proposed.

## Pre-audit rerun

Op, Said and Refused now pass through st_call in the Rust bridge.
The bound constants alone are evaluated while building. The first
capacity test hit a Lean cutpoint failure in function 112. Giving
the converted loop end a local name fixed the check. All 40 board
mutations failed. Three of the first 40 codec mutations survived.
The new tests cover a zero-byte append at the exact end, insufficient
space for a null field and a scalar string starting with a closing
bracket in place of the list. Replaying each changed program failed
case 56. Additional tests check failure precedence and invalid tags.

The archived checkout passed 56 cases per arm and on Wasm. Lean
approved 527 sites, leaving 359 checks. All seven original seeds failed.
The dependent passed its one test, three explicit session checks passed
and the adapter reproduced all 53 Rust vectors. The crate still has zero
tests of its own. The full sampled faults are in the earlier log.

## Pre-audit benchmark

Eight pairs of 50,000 refusal serializations per side
gave a Rust median of 13.43 ms (7.91–22.12) and a K median of
43.30 ms (24.16–51.81). K won 0 pairs. The paired child process
peaked at 26,160 KiB RSS according to wait4. This number can include
the process launch footprint. It cannot distinguish implementations.
Other jobs were running on this machine. These samples replace the
earlier timing file and do not establish integrated performance parity.

## Independent audit follow-up

The former bridge could echo its input and still pass. The replacement
uses ordinal arrays for the ABI. K converts these arrays to JSON with
the Studio field names, and projects incoming JSON to slots. It owns
the schema, order and validation. Rust retains the public types and
converts primitive slot values. The check requires the client to fail
when document() echoes those slots.

The [run](evidence.json) passed 69 Rust cases and eight private cases
on both native builds, Pilot and Wasm. Lean approved 581 sites and
retained 382 checks. All seven fixed mutations failed. The single
session test, three session interactions and two projection checks
passed. The adapter reproduced the 69 oracle cases. The original
Studio crate still has no tests. The adapter targets the session JSON
format. The ignored-value scanner caches 512 delimiters and rescans
a validated prefix beyond that depth, so very deep documents can take
quadratic time. The [audit response](AUDIT-RESPONSE.md) records the
deep JSON failure and the additional mutation results.

For 50,000 refusals the [eight paired measurements](oracle/bench.csv)
gave medians of 5.83 ms for Rust and 18.04 ms for K. K won zero pairs.
The paired child peaked at 26,724 KiB including launch overhead. The
benchmark excludes session traffic and the projection adapter.

## Third audit round (compilers 91ed8193 and 3214567e)

Serialization now goes through K events (st_events) rather than a
RawValue. Ignored members follow serde's IgnoredAny: the syntax is
checked but there is no f64 conversion and no UTF-8 check of ignored
strings. The delimiter stack is an unbounded byte arena.

The [run](evidence.json) on 3214567e passed 104 cases (83 generated,
21 private) on the three test arms and Wasm. Lean approved 771 sites
and kept 495 checks (770 and 496 on 91ed8193). All 12 fixed mutations failed. 15,750,000 generated documents
(1,050,000 per type id) matched the unmodified crate in canonical
bytes, refusals and pretty bytes. One accepted document in four also
matched on the positional round trip. Ignored-value depth is linear: 7,785 ns at
512 levels and 589,909 ns at 40,000 on 3214567e (3,652 and 230,817 on
91ed8193 under different load). The session test, 3 round trips
and 3 document checks passed. Both bypasses failed the client as
required.

The [seed-17 sample](oracle/kmutate.tsv) seeded 450 changes. 12
survive after the new tests, each with a reason in
mutation-survivors.tsv.

Eight [pairs of 50,000 refusals](oracle/bench.csv) on 3214567e gave
medians of 3.00 ms for Rust (1.96 to 5.40) and 9.51 ms for K (5.35 to
21.98). K won 0 of 8 pairs and the median ratio is 3.15 (2.53 on
91ed8193 under different load). Rust stays the faster path on this
workload. Peak RSS of the paired child was 27,276 KiB including launch
overhead. The row remains partial, so no replacement is proposed.
