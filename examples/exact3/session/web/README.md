# Browser sessions in Laser K

Experimental, partial port of exact-session-web. Five files have differential
evidence. The unmodified browser and dependent suites have not run in full.
The table maps the public interface and describes the control boundaries.
[Coverage](coverage.csv) records what has actually moved. A Web instance
has exclusive use of its storage. Independent sessions share no mutable state.

| Rust item | K counterpart | Ownership and lifetime |
|---|---|---|
| Web | SwSession, sw_advance, sw_session | K owns offer counters, offered and live revisions, open state and parked revisions. The driver holds the typed snapshots, lease slots, streams and recovery objects. |
| Web::launch_at | sw_launch_at | Check parent and UTF-8 name before looking up the helper. |
| Web::launch | sw_lookup, sw_start | Resolve the installed pin or checkout helper. Acquire directory before publish, then child and listener. Unwind failed launch in order. |
| Host::about | sw_about | Borrow session identity, source digest and unsupported verbs. |
| Host::send | sw_send, sw_transport, sw_locate, sw_payload | Dispatch read, refusal, local build or wire request. Caller takes the answer. |
| Host::send_journaled | sw_capture, sw_journal | Per-call disposition survives later failure. Keep accepted secure input out of plain replay. |
| InPlaceStyle::edit_holder | sw_holder | Borrow the directory lease holder. |
| InPlaceStyle::send_style | sw_style | Validate imports and source preimage, retain the checked candidate until settlement. |
| InPlaceStyle::send_token | sw_token | Stage a checked design before claiming the write. |
| InPlaceStyle::send_inverse | sw_inverse, sw_design, sw_overlay_paths, sw_restore | Verify import and splice preconditions, prepare a source, token or replacement candidate. |
| InPlaceStyle::ready | sw_reload, sw_restart, sw_listener | Resume pending recovery. Only the accepted listener may replace the live lease. |
| InPlaceStyle::decide_edit | sw_decide, sw_adopt, sw_ack | Consume one offer, publish on acceptance, recover failed acknowledgement outside replay. |
| InPlaceStyle::position | sw_position | Update the offered URL after revision and file checks or publish the live position. |
| InPlaceStyle::replay_checkpoint | sw_replay | Hold the incumbent until handoff. Restore its complete snapshot on failure. |
| InPlaceStyle::replay_style_at | sw_style | Use a place only inside replay. |
| Drop for Web | sw_close | Request close, kill on exchange failure, reap and release remaining resources. |

The private build module maps key, step, launched, edited and reused to
sw_key, sw_receipt, sw_name and sw_build. The host change-range helper
uses sw_changed for texts up to one MiB. Larger texts use
sw_change_begin and sw_change_feed. SwChange retains 64-bit cursors,
requests a pair of byte windows or one old window, and writes the
four wrapping u32 positions required by the optimized host. The driver
can split a UTF-8 scalar between windows. The build owner rotates publication keys, attaches
one changed input when present and publishes ordered steps. A source
shift belongs to the accepted snapshot. A replacement becomes a new
baseline only on acceptance.

The host performs filesystem, child, clock, pipe and lease operations
on request. A completion carries success or failure and borrowed data.
The caller retains external handles through their last use. Byte strings
are UTF-8, lengths and indices u32, offer identifiers u64. Discard
unpublished output on a trap. Retry only where the controller requests it.

## Implemented boundary

Each instance holds one 96-byte SwSession through the generated ABI.
sw_advance is the sole writer. K owns the offer ID, live and offered
revisions, opened state and replay checkpoint. Rust reads these fields
when it constructs host objects. The original twelve-word sw_session
interface converts to the same record and calls the same transition.
The driver supplies a separate 15-word
reply buffer, cleared by sw_fields on every parse. sw_payload also
fills the 112-byte generated SwPayload record and decodes the URL,
refusal and error into a byte loan the length of the line. K distinguishes
absent numbers from zero and projects closed, revisions and relaunched
answers only when their two revision numbers are present. The adapter keeps the original line for nested payloads. Valid control
messages and unit answers require no Rust JSON tree. The million-case
native comparison runs the same receiver with its generic decoder
disabled. The original tests also inspect arbitrary JSON through
Web::read. That test-only projection decodes the validated line into
a Rust Value. Rust still renders diagnostics, parses editReloaded and
Reopened and decodes other Answer payloads. An offer ID is spent
before claiming a write. Only the matching offer can publish the parked
revisions. The driver holds the corresponding source, token or replacement
in a single typed slot. sw_adopt orders the transfers from that slot.
sw_cleanup rejects an orphaned offer. A failed acknowledgement can start
recovery after local publication. sw_replay directs the callback, promotion
or restoration of the incumbent. sw_command emits complete helper control
lines. sw_chunk and the vendored host reader bound the consumed bytes.
The driver drains or writes the requested bytes and flushes each command.

K also chooses the build input handle, step order and status. Input text,
the target and externally owned records are borrowed or passed through.
The vendored session sources implementation indexes authored files,
selects anchors and shifts identities. Its adapter still uses Rust for
contract discovery, typed payloads and filesystem observations. sw_join_path preserves original Unix bytes.
sw_selected_path checks component equality. sw_overlay_paths uses the
session lead’s SesSourcePath rows and SesSourceIndex to find the first
equal path, then sw_overlays
selects one-based path and text handles, reserving zero for the splice.
Rust converts the result to the collection required by the plan builder.
sw_restore uses the vendored Forma parser and declaration index to read
the previous token or dial value. [The committed table](generated/roles.lsrk)
contains the 44 role names and system flags. The Rust oracle checks
its order and every byte against contract_lower::forma_vocab().
sw_lookup_reason writes lookup errors. Rust supplies OS error strings
and the serde_json detail for a malformed manifest.
sw_transport directs claims, writes, flushes and reads. sw_locate directs
style lookup, timing, compilation and refusal. Rust calls the original
plan compiler and publishes through static web. It retains the general
Record and Answer codecs and diagnostic values, performs filesystem,
lease and child operations, and owns some error mapping and cleanup.
Those Rust implementations and the unrun browser and dependent suites
keep the crate below rung 3.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and
RUST_TREE (or EXACT3_BASE) in the environment. Supply CARGO_TARGET_DIR
and LASER_CACHE_DIR to keep build outputs. Otherwise the script creates
disposable directories. Use the pinned Rust toolchain, the offline Cargo
registry, Python 3, Node, Bun and kmutate on PATH.

The check verifies vendored sources, runs Lean, builds the Rust harness
and adapter, compares the native traces and committed vectors, and tests
K on native O3, ASan/UBSan, Pilot and Wasm. It runs both named faults
and 40 sampled mutations per implementation. The first stage runs the
affected replays on Wasm, including indirect callers. A survivor is
tested on the full three-arm K replay. The command uses at most two
mutation jobs. [The sample receipts](oracle/sweep-cache.json) include
the compiler, every joined source, vendored files, vectors, rendered
tests and the programs that read them. An unmatched manifest triggers
fresh sampling. Nine probes check invalidation, including the former
gaps in the port tests and session, Forma and source dependencies.

The native trace must change when a K call or result is bypassed.
The build adapter's public entries are enumerated from its source.
Independent substitutions return stock Rust answers for each of them,
including both window requests. The record probes perturb each key and
status independently. See [the audit response](AUDIT-RESPONSE.md).

The integration_attempt section of evidence.json records the linked web
and Studio test inventory, six executed unit cases and the three expected
failures when build and lookup are bypassed.

* `./check.sh k-only` builds and verifies K without a Rust tree.
* `./check.sh bench` writes paired samples and result capacities to bench.json.
* `./check.sh harvest` refreshes vectors after the native traces agree.
* `./check.sh audit` validates the receipts and runs missing or stale samples.

There are 1,129 authored K implementation lines and two lines of generated
role data. The harness has 2,941 lines directly under oracle. The local
adapter has 1,845 lines and the vendored session sources adapter adds 577. The four
[executable boundary examples](repro/) add 34 lines. Harness, adapter
and example lines receive no Rust coverage credit.
