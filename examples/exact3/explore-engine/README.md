# exact-explore-engine

Experimental partial port of Exact3 fa6a2bcc. The table includes re-exports
from lib.rs. The K functions take scalar values and borrowed slices. The
adapter supplies the Rust types required by the unmodified callers.

| Rust surface | K implementation | State and lifetime |
|---|---|---|
| CannotTake { transition, lacks }, Clone, Debug, Eq, Ord, Display, Error | ee_reason, ee_cannot_take | K selects gate diagnostics and formats the refusal. Rust owns the strings and derived traits. A refusal preserves the subject. |
| HostPolicy::{Discard, Keep}, parse, as_str, Copy, Clone, Debug, Eq | ee_policy, ee_policy_text | K selects the tag, spelling and error. Prepared stores the selection. Rust lends the static string. |
| Prepared, Clone, compile, source, subject_id, plan, host, with_host | ee_prepare, ee_source, ee_config | K owns fixture bytes, stage selection and packed configuration. Rust holds the shared compiled plan and static borrow. A host change updates one handle. |
| catalogue_replays | ee_findings, ee_catalogue | K parses embedded TOML using the base reader and appends two stream cases. Rust converts schedule text and owns returned vectors. |
| schedules | ee_schedules | K builds the breadth-first frontier and emitted histories using the K model and alphabet. Caller grows memory and decodes successful output. |
| Shipping, open | ee_measure | K counts scalar values for measurement. Rust selects the lifecycle, decodes the plan, joins text runs and opens the engine. |
| Harness, new | ee_controls, ee_harness, ee_prepare | K builds control source, checks the root and requests compiler stages. Rust splices syntax nodes and retains two encoded plans. |
| Harness::subject, clock_subject, subject_with | ee_subject | K selects clock and activity flags. The Rust subject borrows the harness and holds build and activity functions. |
| Boundary and blanket impl | ee_drive requests and host.lsrk | Rust dispatches Engine, Calls, Deadlines and ShownInputs and holds opaque capabilities. |
| Subject, can_step, try_step | ee_gate, ee_drive, ee_queue, ee_store, ee_turn, ee_project | K decides admission, requested action, posted FIFO ordering, settlement, slot updates, cancellation and release matching. Rust keeps model witnesses, senders, replies, binding objects, records and projected observation. |
| Subject::problems, cancelled_work, not_driven | ee_project, ee_cancelled, ee_drive | K selects outcomes. Rust retains last-step diagnostic strings and fills problem details. |
| DoorSubject for Subject, step, observe, records, state_key | ee_drive, ee_project, ee_revision, ee_state_key | Rust clones typed results and provides command text. K computes revision and joins key bytes in admitted order. |
| Harness::compare | ee_reference_gate, ee_expect, ee_compare | K owns the separate expected-work lists and fixture transitions. Rust advances the real model, stops each side at its first refusal and supplies observations. |
| Comparison { differences, reference_cannot_take, engine_cannot_take, not_driven, compared, blocked_steps }, Default, Debug | ee_compare, ee_expected_text, ee_call | K counts blocked and compared steps and supplies expected effects. Rust collects the ordered report. |
| Difference { kind, step, detail }, Debug | ee_difference, ee_compare | K compares supplied bytes and classifies verdicts. Rust formats typed values and stores the detail and index. |

The host also uses K for action names, reply encoding, suspension, timer
identity, selected content and slot decoding. Engine snapshots, control maps,
turn traversal and typed effects are still Rust. The adapter replaces all
five original module bodies in a scratch workspace. It still does substantial
work. No source row claims complete ownership or integration.

## Storage

Lengths and indices are u32. Sessions, tickets, byte totals and raw deadline
bits use u64. The caller lends initialized disjoint storage. For schedules a
zero result means discard the unpublished output, grow and retry. Comparison
borrows 96 header words plus ten per command until the report is complete.
A trap discards unpublished work with unknown charge. No process-global
fixture state is used. Catalogue parsing reserves 512 input bytes for the
424-byte pinned document. Growing it requires resizing the event and text
loans. Arbitrary TOML diagnostics and arbitrary larger files are unverified.

## Reproduction

Source lane-env.sh and set RUST_TREE to the pinned workspace. Other checkouts
need LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN
and K_PIN_FILE or K_PIN. Use Rust 1.100.1 with its offline Cargo cache,
Clang, wasm-ld, Python 3, kmutate and Node. The coordinator's compiler-pin file takes
precedence over K_PIN. The K graph is the files in oracle/order joined once,
with imports resolved inside the graph. No Rust source generates K library data.

Run `./check.sh` to verify and build, regenerate both sets of Rust vectors,
compare them to their snapshots, replay them on three builds, exercise
seeded faults, run Wasm, sample mutations with kmutate, then compare both complete Cargo runs. It writes
evidence.json and exits nonzero for the six census failures and the missing
dependent. Cargo logs live in CARGO_TARGET_DIR/ee_verified. The check does
not skip failing tests. Use `python3 oracle/sample.py run` for the separate
kmutate sample with the same environment. Use `./check.sh bench` for ten
alternating pairs of 400,000 policy parses and combined peak RSS.

Oracle code totals 1,173 lines excluding committed vector data and the
18-line check.sh. Adapter scaffolding adds 1,675 lines including the packer
shared with the oracle. Neither counts as ported behavior.

## Current evidence

Five partial production rows reached rung 2. All 236 cases passed the
three native arms and Wasm. The targeted suite refused 61 mutations.
Of 21 independent samples, 20 were refused and the one equivalent change
is explained in mutation-survivors.tsv. Both Cargo runs returned 101 with
95 passes, six identical census failures and one ignored reader case.
Five test files have full native adapter input replay. Test rows carry
rung zero to avoid implying three-build replay of every Rust test input.
See research.md for the remaining ownership gaps and limitations.
