# exact-explore-engine

Experimental partial port of Exact3 fa6a2bcc. The table includes re-exports
from lib.rs. The K functions take scalar values and borrowed slices. The
adapter supplies the Rust types required by the unmodified callers.

| Rust surface | K implementation | State and lifetime |
|---|---|---|
| CannotTake { transition, lacks }, Clone, Debug, Eq, Ord, Display, Error | ee_reason, ee_cannot_take | K selects gate diagnostics and formats the refusal. Rust owns the strings and derived traits. A refusal preserves the subject. |
| HostPolicy::{Discard, Keep}, parse, as_str, Copy, Clone, Debug, Eq | ee_policy, ee_policy_text | K selects the tag, spelling and error. Prepared stores the selection. Rust lends the static string. |
| Prepared, Clone, compile, source, subject_id, plan, host, with_host | ee_prepare, ee_source_span, ee_config, ee_config_field, ee_fixture_error | K owns fixture bytes, compiler stage and error selection, and configuration. Rust holds shared plans and lends static text. |
| catalogue_replays | ee_findings, ee_catalogue, ee_replay_row, ee_decode_schedule | K traverses the TOML events, appends two stream cases and decodes schedules including checkpoint images and error text. Rust builds typed vectors and constructs private DurableState values from K output. |
| schedules | ee_schedules, ee_schedule_span | K builds the breadth-first frontier and emitted histories using the K model and alphabet. Caller grows memory and decodes successful output. |
| Shipping, open | ee_metrics, ee_measure | K streams runs, retains the first font size and computes width, baseline and height. Rust selects the lifecycle, decodes the plan and opens the engine. |
| Harness, new | ee_controls, ee_mount, ee_mount_reason, ee_prepare | K requests each compilation and assembly stage and selects errors. Rust splices typed syntax nodes and retains the encoded plans. |
| Harness::subject, clock_subject, subject_with | ee_subject | K selects clock and activity flags. The Rust subject borrows the harness and holds build and activity functions. |
| Boundary and blanket impl | ee_dispatch, ee_display, ee_delivery_request, ee_write_effect, ee_apply_turn | K indexes shown controls and orders delivery requests. Rust invokes Engine, Calls, Deadlines and ShownInputs and holds opaque capabilities. |
| Subject, can_step, try_step | model_session, ee_gate, ee_dispatch, ee_publish, ee_queue, ee_pending, ee_bind, ee_end, ee_store, ee_turn, ee_project | K owns the model session, admission, both FIFOs, ticket and session indices, settlement, cancellation and release matching. K maintains senders and projected records. Rust holds typed capabilities and projected observations. |
| Subject::problems, cancelled_work, not_driven | ee_project, ee_cancelled, ee_drive, ee_problem | K selects outcomes and formats missing ticket sets. Rust lends static not-driven messages and holds returned strings. |
| DoorSubject for Subject, step, observe, records, state_key | ee_publish, ee_commit, ee_history, ee_revision, ee_state_key | K patches model rows, indexes the published records and renders keys in admitted order. Rust decodes the result. |
| Harness::compare | model_session, ee_reference_gate, ee_expect, ee_sides, ee_finish_step | K runs a separate model session, projects expected effects and stops each side at its first refusal. Rust dispatches engine requests and supplies observations. |
| Comparison { differences, reference_cannot_take, engine_cannot_take, not_driven, compared, blocked_steps }, Default, Debug | ee_compare, ee_expected_text, ee_call, ee_channels, ee_report | K counts blocked and compared steps, supplies expectations and stores ordered differences. Rust constructs the public values. |
| Difference { kind, step, detail }, Debug | ee_difference, ee_compare, ee_report | K formats and compares all five channels and writes names, details and indices. Rust materializes public strings. |

The host also uses K for action names, reply encoding, suspension, timer
identity, selected content and slot decoding. Engine snapshots,
capability extraction and turn traversal still use Rust. K owns the effect rows. The adapter replaces all
five original module bodies in a scratch workspace. It still does substantial
work. No source row claims complete ownership or integration.

## Effect and history storage

The host and comparison modules import EeEffect from fields.lsrk. The
generated ABI lends typed arrays with a header and a separate byte buffer.
Calls append in issue order. Writes use an upper-bound search so equal
names keep their original turn order. The insertion moves the suffix
and can cost linear time in the current step. On a short report buffer
K restores both cursors before requesting more space. The fixture edit
uses EeMetrics to accumulate text without a temporary joined string.

The subject publishes into the K model session. It removes missing
releases and patches waited verdicts before emitting a typed response.
The publication index lets the tests project a turn without publishing
it. The adapter reconstructs records from a scratch view on request.

## Storage

Lengths and indices are u32. Sessions, tickets, byte totals and raw deadline
bits use u64. The caller lends initialized disjoint storage. For schedules a
zero result means discard the unpublished output, grow and retry. Comparison
borrows 96 header words plus ten per command until the report is complete.
Report text and indices use separate growable loans. Each live model
session starts with 1,024 u64 words. A capacity refusal grows storage
and retries. A prospective step uses a copy to preserve the admitted
prefix on refusal. A trap discards unpublished work with unknown charge.
No process-global fixture state is used.

ee_findings takes a text loan as long as its input and 13 event words
per byte plus two rows. A capacity refusal returns 4294967292 and the
caller can grow and retry. Only the constant catalogue uses fixed loans
sized to its 424 bytes. Exact diagnostics for arbitrary edited TOML
documents are outside this public API. ee_decode_schedule returns zero
for retry. On error, scratch words 5 and 6 locate the diagnostic bytes.
On success, each RestoreFrom row carries an offset and length into the
same scratch loan. Consume those spans before reusing the loan.

The post queue uses a circular buffer. The settlement, ticket and
control directories use sorted runs described by the bits of their
count. A lookup visits the runs, and insertion sorts only the affected
suffix. Physical rows are private. Turn state is ordered before publication.

## Reproduction

In the lane, source lane-env.sh. A separate checkout needs RUST_TREE
pointing at the pinned Rust tree, EXACT3_PIN, LASER, LASER_LEAN_CHECK,
K_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR. LASER_PIN, when supplied,
must match K_PIN. Use Rust 1.100.1 with its offline Cargo cache, Clang,
wasm-ld, Python 3, kmutate and Node. The driver reads library locations
from Cargo JSON. It compares shared files byte for byte with the latest base snapshot and
its committed digests. A standalone export uses the digests alone.
The K library consists of the files in oracle/order joined once,
with one import per shared type from fields.lsrk. The join also extracts the private numeric and Debug writer helpers named in oracle/join.py. Its build needs
no Rust source. To prepare just this input, run the following at the
crate root with a writable scratch directory in TMPDIR.

```sh
cp fields.lsrk "$TMPDIR/"
PYTHONPATH=oracle python3 -B -c 'import join; print(join.source(), end="")' > "$TMPDIR/ee.lsrk"
"$LASER" verify "$TMPDIR/ee.lsrk" --lean --json
```

Run `./check.sh` to verify and build, regenerate both Rust vector sets,
compare them with the snapshots, run three native arms and Wasm, seed
faults and compare the two unfiltered Cargo runs. The driver finds
artifacts in Cargo's JSON messages and writes logs to
`CARGO_TARGET_DIR/ee_sessions`. A reference failure must recur with
the same test name, outcome and diagnostic. A compilation failure,
a missing suite or an extra failing case fails the comparison. Passing
this comparison alone gives no rung 3 credit.

The public harvester must reproduce the Rust snapshot through the
compiled adapter. The driver collects successful returns at the K ABI.
`oracle/adapter.json` records the reviewed Rust consumers, including
the test-only views. Compare changes to those files against the Rust
body and the K interface before refreshing the manifest. The negative
controls keep the K calls present while discarding answers. The formatter
also has a runtime output test. See [the audit response](AUDIT-RESPONSE.md).

Use `python3 oracle/sample.py run` with the same environment to sweep
invalidated files. Each sample covers 40 edits with seed 1. A Wasm
build first replays the selected vectors. Only survivors need the full
replay. The check verifies the input hashes for retained results.
`./check.sh bench` times ten alternating pairs of 400,000 policy parses
and reports combined peak RSS. `python3 repro/probe.py` checks for
the five missing provider functions documented in research.md.

### Representation limits

The K source lookup borrows scratch sized to the immutable source
storage. State keys use explicit end offsets so U+0000 inside a command
survives the newline join. Retry buffers grow to the u32 slice limit.
The bindings still reject a single loan with 2^32 elements and some
operations require more than one word per input byte or record. There
is no streaming equivalent for an arbitrarily large schedule or model.
All arithmetic comparisons here use the pinned host-dev profile.

## Audit coverage

The seeded generator in oracle/grammar.rs runs one million cases per
entry. It compares complete schedule results, errors and canonical
checkpoint bytes, TOML finding fields, text measurements, controls,
formatted output, state slots, serials and binary replies. The generated measurements include both zeros, both infinities, NaN
and positive and negative subnormals. Arithmetic NaNs compare by class.
Copied height and baseline are compared by bits, including NaNs. All other floating-point results compare by bits, including
signed zero. oracle/edges.lsrk runs in the main three-arm replay and
Wasm as well as the mutation subsets. See [the audit response](AUDIT-RESPONSE.md)
for individual findings and [research.md](research.md) for limitations.

## Results on 3214567e

The production graph has 2,554 Lean approvals and 2,420 runtime checks.
All 323 replays passed on native O3, ASan/UBSan, Pilot and Wasm32.
They include 93 public and 158 private Rust vectors, 19 misuse tests,
41 edge cases and 12 additional guard tests. All 123 targeted edits
produced failing tests. Of 280 sampled edits, 278 were refused and
two were equivalent. Each of the seven files has 40 samples on
3214567e. See mutation-survivors.tsv for the root flag and the policy
tag that the immutable catalogue cannot produce.

The public adapter probe matched all 93 vectors. The ABI trace reached
63 names in Cargo, 10 in the public probe and 4 in dedicated consumer
probes, covering 67 distinct names overall. The guard rejected all 67
omissions and all 67 discarded-answer builds. The latter were rejected
by a source check after type-checking. The separate runtime canary
confirmed that CannotTake::fmt consumes K output. Both Cargo runs
passed 95 tests, failed the same six census tests and ignored one.
The ten suites had identical names, outcomes and diagnostics.
Cargo metadata found no dependent. The comparison passed while
rung 3 remains unearned. All five source rows remain partial at rung 2.
Five test files have full input replay and fourteen lack full replay.
