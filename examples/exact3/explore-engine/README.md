# exact-explore-engine

Experimental partial port of Exact3 fa6a2bcc. The table includes re-exports
from lib.rs. The K functions take scalar values and borrowed slices. The
adapter supplies the Rust types required by the unmodified callers.

| Rust surface | K implementation | State and lifetime |
|---|---|---|
| CannotTake { transition, lacks }, Clone, Debug, Eq, Ord, Display, Error | ee_reason, ee_cannot_take | K selects gate diagnostics and formats the refusal. Rust owns the strings and derived traits. A refusal preserves the subject. |
| HostPolicy::{Discard, Keep}, parse, as_str, Copy, Clone, Debug, Eq | ee_policy, ee_policy_text | K selects the tag, spelling and error. Prepared stores the selection. Rust lends the static string. |
| Prepared, Clone, compile, source, subject_id, plan, host, with_host | ee_prepare, ee_source, ee_config, ee_config_field, ee_compile_error | K owns fixture bytes, compiler stage and error selection, and configuration. Rust holds shared plans and lends static text. |
| catalogue_replays | ee_findings, ee_catalogue, ee_decode_schedule | K traverses the TOML events, appends two stream cases and decodes schedules. Rust materializes public vectors. |
| schedules | ee_schedules | K builds the breadth-first frontier and emitted histories using the K model and alphabet. Caller grows memory and decodes successful output. |
| Shipping, open | ee_measure | K counts scalar values for measurement. Rust selects the lifecycle, decodes the plan, joins text runs and opens the engine. |
| Harness, new | ee_controls, ee_mount, ee_mount_reason, ee_prepare | K requests each compilation and assembly stage and selects errors. Rust splices typed syntax nodes and retains the encoded plans. |
| Harness::subject, clock_subject, subject_with | ee_subject | K selects clock and activity flags. The Rust subject borrows the harness and holds build and activity functions. |
| Boundary and blanket impl | ee_drive, ee_display, ee_delivery_request | K indexes shown controls and orders delivery requests. Rust invokes Engine, Calls, Deadlines and ShownInputs and holds opaque capabilities. |
| Subject, can_step, try_step | model_session, ee_gate, ee_drive, ee_queue, ee_pending, ee_bind, ee_end, ee_store, ee_turn, ee_project | K owns the model session, admission, both FIFOs, ticket and session indices, settlement, cancellation and release matching. Rust holds typed capabilities, projected observations and records. |
| Subject::problems, cancelled_work, not_driven | ee_project, ee_cancelled, ee_drive | K selects outcomes. Rust retains last-step diagnostic strings and fills problem details. |
| DoorSubject for Subject, step, observe, records, state_key | ee_drive, ee_project, ee_revision, ee_state_key | Rust clones typed results and provides command text. K computes revision and joins key bytes in admitted order. |
| Harness::compare | model_session, ee_reference_gate, ee_expect, ee_sides, ee_finish_step | K runs a separate model session, projects expected effects and stops each side at its first refusal. Rust dispatches engine requests and supplies observations. |
| Comparison { differences, reference_cannot_take, engine_cannot_take, not_driven, compared, blocked_steps }, Default, Debug | ee_compare, ee_expected_text, ee_call, ee_report | K counts blocked and compared steps, supplies expectations and stores ordered differences. Rust constructs the public values. |
| Difference { kind, step, detail }, Debug | ee_difference, ee_compare, ee_report | Rust formats typed Debug inputs. K compares bytes, classifies verdicts and writes channel names, details and indices. |

The host also uses K for action names, reply encoding, suspension, timer
identity, selected content and slot decoding. Engine snapshots,
turn traversal and typed effects are still Rust. The adapter replaces all
five original module bodies in a scratch workspace. It still does substantial
work. No source row claims complete ownership or integration.

## Storage

Lengths and indices are u32. Sessions, tickets, byte totals and raw deadline
bits use u64. The caller lends initialized disjoint storage. For schedules a
zero result means discard the unpublished output, grow and retry. Comparison
borrows 96 header words plus ten per command until the report is complete.
Report text and indices use separate growable loans. Each live model
session starts with 1,024 u64 words. A capacity refusal grows storage
and retries. A prospective step uses a copy to preserve the admitted
prefix on refusal. A trap discards unpublished work with unknown charge. No process-global
fixture state is used. Catalogue parsing reserves 512 input bytes for the
424-byte pinned document. Growing it requires resizing the event and text
loans. Arbitrary TOML diagnostics and arbitrary larger files are unverified.

## Reproduction

In the lane, source lane-env.sh. A separate checkout needs RUST_TREE
pointing at the pinned Rust tree, EXACT3_PIN, LASER, LASER_LEAN_CHECK,
K_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR. LASER_PIN, when supplied,
must match K_PIN. Use Rust 1.100.1 with its offline Cargo cache, Clang,
wasm-ld, Python 3, kmutate and Node. The driver reads library locations
from Cargo JSON. The K library consists of the files in oracle/order
joined once, with imports resolved inside the graph. Its build needs
no Rust source. To prepare just this input, run the following at the
crate root with a writable scratch directory in TMPDIR.

```sh
PYTHONPATH=oracle python3 -B -c 'import join; print(join.source(), end="")' > "$TMPDIR/ee.lsrk"
"$LASER" verify "$TMPDIR/ee.lsrk" --lean --json
```

Run `./check.sh` to verify and build, regenerate both Rust vector sets,
compare them with the snapshots, run three native arms and Wasm, seed
faults and compare the two unfiltered Cargo runs. The Cargo tests run
alongside the independent K checks. Logs go to CARGO_TARGET_DIR/ee_sessions.
The script writes evidence.json and exits nonzero for the census failures
and missing dependent. Use `python3 oracle/sample.py run` for the separate
kmutate sample or `./check.sh bench` for ten alternating pairs of 400,000
policy parses and combined peak RSS. `python3 repro/probe.py` checks for
the five missing provider functions documented in research.md.

The seven local K files total 1,407 lines. Oracle code adds 1,440 lines
excluding vector data and the 21-line check.sh. Adapter scaffolding adds
2,311 lines including the shared packer and model decoders. The 33 lines
of negative probes, the oracle, adapter and vendor tree earn no coverage.

## Current evidence

All five production rows are partial at rung 2. The 270 cases passed
native O3, forced ASan/UBSan, Pilot and Wasm. Each of 72 targeted
mutations failed a test. The separate sample refused all 21 changes,
including two syntactically invalid edits. Five test files have full
native adapter input replay. Test rows carry rung zero because these
runs do not establish three-build replay for every Rust test input.

The reference and adapter each passed 95 tests, failed the same six
census cases and ignored one reader case. Both Cargo runs exited 101.
The collector returned 1. No workspace package depends on this crate.
See research.md for the missing provider operations and evidence limits.
