# exact-game-web in Laser K

This experimental port covers the portable parts of the browser shell.
[Coverage](coverage.csv) distinguishes 11 partial files, 11 replayed
test files and one untouched platform entry. The 11 partial files use
runtime K bindings. The surrounding Rust still contains substantial
host, dependency and type-specific logic. The whole crate cannot yet
run independently of Rust.

## Interface and ownership

Names below omit the `gw_` prefix for web operations. The library stores
scalars and borrows disjoint slices per call. Indexes and lengths use
u32. A failed writer returns all ones and the caller discards the
unpublished region. A trap discards the job. The adapter owns physical
storage across calls. A reader or callback is never reconstructed from
a number in K.

| Rust public interface | K counterpart and owner |
|---|---|
| core, Entry, Reader, Renderer, Unread, KEPT, DeliverySeed, Seed, Capabilities, scenario | dependency reexports, unchanged handles and constants |
| WebGame, producers, renderer, identity, inspect | Rust callbacks under the session guard during make, adopt and state. Renderer and Sim belong to exact-game-session |
| Session, new, shared, set_capabilities | shell state plus a borrowed session handle. Host stores game, capabilities and callback handles |
| bytes, output, message, code, allocate, message_bytes, done | reserve and status. Rust manages Vec growth, refusal objects and message lifetime. K writes portable outputs |
| stamp, take_stamp, clamped, enqueue_deferred, flush_queued, input | stamp, consume, admit, order and dispatch. K owns queue order, stamp consumption and retry cursor. Host holds opaque payloads until release or delivery |
| make, make_supplied, supply | seed, reset and word. Origin and content calls go to session |
| attach, resize, detach, looks | view and size. Rust calls the decoder and installer. Session holds view and look objects |
| live, advance, clock | time, due, dispatch, waiting, turn and clock. Session reports due ticks, K schedules, counts clamps and writes the receipt |
| reader, take, seed_delivery, hold, rewind, confirm | reset and status. Rust forwards reader and rollback requests. Session owns checkpoint and reader |
| encode, frame, frame_with, report, arena_len, staged | stage over command tags. GPU owns frame wire codec. Rust stores arena length, dispatches the post hook and publishes the frame |
| hash, save, load, load_supplied, rebuild, state | gd_hex16, reset, state and status. Session owns save, load and rebuild |
| wants_frame, panicked, world, next_tick | wants and next plus session reads. Session owns poisoning |
| adopt_staged, adopt_staged_supplied, probe_fork, forked_save, commit_staged, save_with_content, reconcile_actions, holding_actions | adopt, diagnostic, adopted, budget, probe, actions and holding. Session retains staged game, fork and save |
| HostRecord, kind, name, payload | row and refusal writers, owned bytes released after packet transfer |
| Bridge, new, history, omit, take, bridge_messages, bridge_holding | take, offer, packet, held and reject. K indexes held sizes and omissions. Rust retains pending rows, deferred names and reader handles, enumerates messages and calls the holding codec |
| devices::install, install_with_wheel, rebind, rebind_with_wheel, rows | wheel and binding. Bindings owns conflicts and configuration |
| devices::key, button, pointer, action, focus, lock, motion, wheel, wheel_scaled, canvas_wheel, virtual_motion | control validation and dispatch. Session performs device requests |
| devices::pad_join, pad_leave, pad_button, pad_axis, pad_resume, Physical, keys, actions, buttons, pads | control and buttons. Data supplies decoded fields, session owns held controls |
| panic::claim, panic_message, panic_len | claim and receipt. Instance owns atomic, mutex and hook. K bounds text and typed writes |
| schema::render, print, Bridge, new, publication, message_in, message_out, render, print | name, index, payload, shape, export, scope, key, include, collision, reason and clash. Rust reflects game types, stores declared shapes, visits fields, supplies Debug labels, joins lines and prints |
| calls!, export!, export_looks!, export_pipeline_warmup!, proof_exports!, export_bridge!, export_messages!, export_devices!, export_gamepad!, export_virtual_controls! | compile-time Rust ABI declarations. Session calls as above. visible and release choose poison behavior. Scenario owns proof exports |
| canvas2d SEED, ACTIONS, SPRITE, Sprite (x, cell, score), Walk, Game and WebGame impls, replay, main, wasm exports | canvas, walk and replay. Host declares game metadata, links Game, drives Sim and handles CLI and Wasm |

## Storage contracts

* The stamp slot holds raw f64 bits. Consuming it at the
  single-threaded call boundary replaces it with the absent sentinel.
  Order is a stable permutation over callback slots. Dispatch retains
  [ticks run, consumed slots, clamps]. It charges delivery before
  issuing it, including on refusal, and commits an advance only after
  success. The host drops the consumed prefix and retains the suffix.
* Each held entry is a little-endian payload length and name length
  followed by UTF-8 bytes. The same layout stores omission membership.
  Packet planning charges encoded value bytes only on acceptance and
  limits a transfer to 65,536 bytes including the count. An epoch change
  drops the previous snapshot. Only names wait for room after aggregate
  refusal. The next reader loan supplies fresh values.
* The panic buffer has 1,024 bytes. The low 16 bits hold length and bit
  16 locks further writes after truncation. Typed overflow resets to
  E0002. The instance owns the hook and serializes access.
* The schema index permutes one-based handles into a borrowed table.
  An id collision compares names and asks the host for shape equality.
  K chooses refusal, reuse or completion of a previously bare entry.
  Renderers publish only after validating their entire input.

## Reproduce

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the pinned RUSTUP_TOOLCHAIN set. Supply
EXACT3_PIN for a reference copy without Git metadata. The compiler
revision comes from KPORT/compiler-pin or the compiler checkout. The
runner uses the offline Cargo cache, the wasm32-unknown-unknown target,
Clang, llvm-ar, Python 3 and Node.

```sh
./check.sh
./check.sh bench
./check.sh audit
```

The first command joins the K sources in sources.order and verifies and
builds them before reading any Rust source. It then rebuilds two
disposable Cargo workspaces, checks stock observations against the
committed vectors, tests K on all three builds and Wasm, refuses the
seeded faults in oracle/mutations, compares native float formatting,
runs the unchanged Rust tests and both dependents, and compares calls
into release Wasm. It writes [evidence.json](evidence.json). Stock and
linked builds share no edited sources. The only modified game/web copy
is under the build directory.

The second command prints nine raw paired stamp samples. The third is
the slower independent kmutate audit. It verifies all outcomes against
the survivor ledger and writes mutation-audit.tsv. To examine one source,
run `bash oracle/audit.sh bytes.lsrk`. Raw results go under
CARGO_TARGET_DIR/web_audit.
See [research](research.md) for limitations and the survivor ledger.

Scaffolding is excluded from coverage. There are 2,101 Rust lines in
oracle/adapter including interface declarations, host effects, original
macro bodies and remaining Rust behavior. The Rust probe, benchmark
and differential sources in oracle/*.rs total 291 lines. Generated
bindings, generated test cases and copies of the unchanged tests are
build outputs. All 740 lines in the 11 top-level K sources are local.
Vendor sources are unchanged dependency snapshots.
