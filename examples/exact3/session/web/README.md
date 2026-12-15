# Browser sessions in Laser K

Experimental, partial port of exact-session-web. Five files have differential
evidence. The unmodified browser and dependent suites have not run in full.
The table maps the public interface and describes the control boundaries.
[Coverage](coverage.csv) records what has actually moved. A Web instance
has exclusive use of its storage. Independent sessions share no mutable state.

| Rust item | K counterpart | Ownership and lifetime |
|---|---|---|
| Web | sw_session | K owns offer counters, offered and live revisions, open state and parked revisions. The driver holds the typed snapshots, lease slots, streams and recovery objects. |
| Web::launch_at | sw_launch_at | Check parent and UTF-8 name before looking up the helper. |
| Web::launch | sw_lookup, sw_start | Resolve the installed pin or checkout helper. Acquire directory before publish, then child and listener. Unwind failed launch in order. |
| Host::about | sw_about | Borrow session identity, source digest and unsupported verbs. |
| Host::send | sw_send, sw_transport, sw_locate | Dispatch read, refusal, local build or wire request. Caller takes the answer. |
| Host::send_journaled | sw_capture, sw_journal | Per-call disposition survives later failure. Keep accepted secure input out of plain replay. |
| InPlaceStyle::edit_holder | sw_holder | Borrow the directory lease holder. |
| InPlaceStyle::send_style | sw_style | Validate imports and source preimage, retain the checked candidate until settlement. |
| InPlaceStyle::send_token | sw_token | Stage a checked design before claiming the write. |
| InPlaceStyle::send_inverse | sw_inverse, sw_design, sw_overlays | Verify import and splice preconditions, prepare a source, token or replacement candidate. |
| InPlaceStyle::ready | sw_reload, sw_restart, sw_listener | Resume pending recovery. Only the accepted listener may replace the live lease. |
| InPlaceStyle::decide_edit | sw_decide, sw_adopt, sw_ack | Consume one offer, publish on acceptance, recover failed acknowledgement outside replay. |
| InPlaceStyle::position | sw_position | Update the offered URL after revision and file checks or publish the live position. |
| InPlaceStyle::replay_checkpoint | sw_replay | Hold the incumbent until handoff. Restore its complete snapshot on failure. |
| InPlaceStyle::replay_style_at | sw_style | Use a place only inside replay. |
| Drop for Web | sw_close | Request close, kill on exchange failure, reap and release remaining resources. |

The private build module maps key, step, launched, edited and reused to
sw_key, sw_receipt, sw_name and sw_build. The build owner rotates publication keys, attaches
one changed input when present and publishes ordered steps. A source
shift belongs to the accepted snapshot. A replacement becomes a new
baseline only on acceptance.

The host performs filesystem, child, clock, pipe and lease operations
on request. A completion carries success or failure and borrowed data.
The caller retains external handles through their last use. Byte strings
are UTF-8, lengths and indices u32, offer identifiers u64. Discard
unpublished output on a trap. Retry only where the controller requests it.

## Implemented boundary

Each instance lends K twelve u64 words. It supplies a separate 15-word
reply buffer, cleared by sw_fields on every parse. An offer ID is spent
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
contract discovery, typed payloads and path observations. sw_overlays
selects one-based path and text handles, reserving zero for the splice.
Rust converts the result to the collection required by the plan builder.
sw_transport directs claims, writes, flushes and reads. sw_locate directs
style lookup, timing, compilation and refusal. Rust calls the original
plan compiler and publishes through static web. It retains the general
Record and Answer codecs and diagnostic values, performs filesystem,
lease and child operations, and owns some error mapping and cleanup.
Those Rust implementations and the unrun browser and dependent suites
keep the crate below rung 3.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN set by the port
environment. Outside a lane, the shared environment script defaults
RUST_TREE to EXACT3_BASE and creates disposable output directories if
necessary. Use the pinned Rust toolchain, Python 3, Node, Bun and the
offline Cargo registry. The check writes generated sources and binaries
under CARGO_TARGET_DIR. It verifies vendored files, runs Lean, rebuilds
both oracles with Cargo release dependencies, compares committed vectors,
executes all three native/Pilot arms and Wasm, and refuses named faults.
It compiles the original web and studio tests, runs six permitted tests
and checks that bypassing two K calls fails three of them. The native
trace separately skips ten adapter calls one at a time. Each omission
must change a Rust observation, including a failed checkpoint assertion
when the initial build is omitted. The integration_attempt section of
evidence.json reports that scope.

* `./check.sh k-only` builds and verifies K without reading Rust sources.
* `./check.sh bench` writes raw paired samples and result capacities to bench.json.
* `./check.sh harvest` refreshes vectors after the two native traces agree.
* `./check.sh audit` reruns kmutate on every implementation file. The
  default check validates the saved sample logs against their source lines.
  The sampled audit is separate from the named mutations run every time.

The harness has 1,857 source lines directly under oracle, including K
tests and the pipe fixture. The local adapter has 1,431 lines including
its overlay scripts. The vendored session sources adapter adds 545 lines.
The two [executable boundary examples](repro/) add 20 lines. All are
excluded from the 776 implementation lines and from Rust coverage credit.
