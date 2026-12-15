# Browser sessions in Laser K

Experimental port of exact-session-web. The table is the intended interface.
[Coverage](coverage.csv) records what has actually moved. A Web instance
has exclusive use of its storage. Independent sessions share no mutable state.

| Rust item | K counterpart | Ownership and lifetime |
|---|---|---|
| Web | sw_session | Session owns live and launch snapshots, lease slots, helper streams, one edit offer, recovery and replay state until close or drop. |
| Web::launch_at | sw_launch_at | Check parent and UTF-8 name before looking up the helper. |
| Web::launch | sw_lookup, sw_start | Resolve the installed pin or checkout helper. Acquire directory before publish, then child and listener. Unwind failed launch in order. |
| Host::about | sw_about | Borrow session identity, source digest and unsupported verbs. |
| Host::send | sw_send | Dispatch read, refusal, local build or wire request. Caller takes the answer. |
| Host::send_journaled | sw_capture, sw_journal | Per-call disposition survives later failure. Keep accepted secure input out of plain replay. |
| InPlaceStyle::edit_holder | sw_holder | Borrow the directory lease holder. |
| InPlaceStyle::send_style | sw_style | Validate imports and source preimage, retain the checked candidate until settlement. |
| InPlaceStyle::send_token | sw_token | Stage a checked design before claiming the write. |
| InPlaceStyle::send_inverse | sw_inverse | Verify import and splice preconditions, prepare a source, token or replacement candidate. |
| InPlaceStyle::ready | sw_reload | Resume pending recovery. Only the accepted listener may replace the live lease. |
| InPlaceStyle::decide_edit | sw_decide, sw_ack | Consume one offer, publish on acceptance, recover failed acknowledgement outside replay. |
| InPlaceStyle::position | sw_position | Update the offered URL after revision and file checks or publish the live position. |
| InPlaceStyle::replay_checkpoint | sw_replay | Hold the incumbent until handoff. Restore its complete snapshot on failure. |
| InPlaceStyle::replay_style_at | sw_style | Use a place only inside replay. |
| Drop for Web | sw_close | Request close, kill on exchange failure, reap and release remaining resources. |

The private build module maps key, step, launched, edited and reused to
sw_key and sw_build. The build owner rotates publication keys, attaches
one changed input when present and publishes ordered steps. A source
shift belongs to the accepted snapshot. A replacement becomes a new
baseline only on acceptance.

The host performs filesystem, child, clock, pipe and lease operations
on request. A completion carries success or failure and borrowed data.
The caller retains external handles through their last use. Byte strings
are UTF-8, lengths and indices u32, offer identifiers u64. Discard
unpublished output on a trap. Retry only where the controller requests it.

## Reproduction

Run `./check.sh` and `./check.sh bench` with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN and K_PIN set
by the port environment. Build output belongs in scratch. Rust harness
and adapter sizes are both zero at the interface checkpoint.
