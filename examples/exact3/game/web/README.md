# exact-game-web in Laser K

Experimental browser shell at Exact3 fa6a2bcc. The interface below is the
port plan. See coverage.csv for what actually runs. All K operations use
the gw_ prefix. Calls borrow disjoint slices for one step. The owner
publishes the returned length only on success. A trap discards the job.

| Rust public interface | K counterpart and owner |
|---|---|
| core, Entry, Reader, Renderer, Unread, KEPT, DeliverySeed, Seed, Capabilities, scenario | dependency reexports, unchanged handles and constants |
| WebGame, producers, renderer, identity, inspect | game callbacks requested under the session guard by make, adopt and state. Renderer and Sim belong to exact-game-session |
| Session, new, shared, set_capabilities | shell state plus a borrowed session handle. Host stores game, capabilities and callback handles |
| bytes, output, message, code, allocate, message_bytes, done | reserve, status, message and output writers. Host lends Vec storage, K sets sizes and publication status |
| stamp, take_stamp, clamped, enqueue_deferred, flush_queued, input | stamp, order and dispatch. K owns queue order, stamp consumption and retry cursor. Host holds opaque payloads until release or delivery |
| make, make_supplied, supply | seed, reset and word. Origin and content calls go to session |
| attach, resize, detach, looks | view, size and encode. Session holds view and look objects |
| live, advance, clock | time, dispatch, turn and clock. Session reports due ticks, K schedules, counts clamps and writes the receipt |
| reader, take, seed_delivery, hold, rewind, confirm | reader and rollback requests, reset and status. Session owns checkpoint and reader |
| encode, frame, frame_with, report, arena_len, staged | stage and output. GPU owns frame wire codec, game owns the post hook |
| hash, save, load, load_supplied, rebuild, state | hex, reset, state and status. Session owns save, load and rebuild |
| wants_frame, panicked, world, next_tick | wants and next plus session reads. Session owns poisoning |
| adopt_staged, adopt_staged_supplied, probe_fork, forked_save, commit_staged, save_with_content, reconcile_actions, holding_actions | adopt, probe, action parser and writers. Session retains staged game, fork and save |
| HostRecord, kind, name, payload | row and refusal writers, owned bytes released after packet transfer |
| Bridge, new, history, omit, take, bridge_messages, bridge_holding | epoch, offer, packet and holding. Bridge owns pending rows, held sizes, omitted and deferred names. Session owns reader handles |
| devices::install, install_with_wheel, rebind, rebind_with_wheel, rows | wheel gate and binding row scanner. Bindings owns conflicts and configuration |
| devices::key, button, pointer, action, focus, lock, motion, wheel, wheel_scaled, canvas_wheel, virtual_motion | control validation and dispatch. Session performs device requests |
| devices::pad_join, pad_leave, pad_button, pad_axis, pad_resume, Physical, keys, actions, buttons, pads | control and pad expansion. Data supplies decoded fields, session owns held controls |
| panic::claim, panic_message, panic_len | claim and receipt. Instance owns atomic, mutex and hook. K bounds text and typed writes |
| schema::render, print, Bridge, new, publication, message_in, message_out, render, print | table, shape, names and page writers. Host reflects game types and prints completed bytes |
| calls!, export!, export_looks!, export_pipeline_warmup!, proof_exports!, export_bridge!, export_messages!, export_devices!, export_gamepad!, export_virtual_controls! | compile-time Rust ABI declarations. Session calls as above, K decides visibility and release. Scenario owns proof exports |
| canvas2d SEED, ACTIONS, SPRITE, Sprite (x, cell, score), Walk, Game and WebGame impls, replay, main, wasm exports | walk, replay and schema requests. Host links game and runs Sim |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. `./check.sh bench` measures paired
optimized calls. Oracle and adapter code are scaffolding, excluded from
coverage. No shipping Rust is changed.
