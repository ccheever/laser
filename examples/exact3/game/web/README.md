# exact-game-web in Laser K

[Audit response](AUDIT-RESPONSE.md) · [Evidence](evidence.json)

[Coverage](coverage.csv) records seven complete implementations, four
partial implementations, eleven replayed tests and one untouched Wasm
entry. The port still depends on Rust for the consumer macro interface
and open callbacks. All eleven implementation rows use K at runtime.
The complete rows use typed host loans and dependency calls. Their
portable choices, transitions, formatting and failure rules are in K.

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
| bytes, output, message, code, allocate, message_bytes, done | extent, reserve and status. Rust manages Vec growth, refusal objects and message lifetime. K writes portable outputs |
| stamp, take_stamp, clamped, enqueue_deferred, flush_queued, input | stamp, consume, input, admit, order, dispatch and delivery. K owns queue order, stamp consumption and retry cursor. Host holds opaque payloads until release or delivery |
| make, make_supplied, supply | seed, reset and word. Origin and content calls go to session |
| attach, resize, detach, looks | view and size. Rust calls the decoder and installer. Session holds view and look objects |
| live, advance, clock | live, time, due, dispatch, waiting, turn, effect and clock. Session reports due ticks, K schedules, counts clamps and writes the receipt |
| reader, take, seed_delivery, hold, rewind, confirm | reset and status. Rust forwards reader and rollback requests. Session owns checkpoint and reader |
| encode, frame, frame_with, report, arena_len, staged | effect for frame and post-hook order, stage over command tags. GPU owns frame wire codec. Rust stores arena length, dispatches the post hook and publishes the frame |
| hash, save, load, load_supplied, rebuild, state | effect, gd_hex16, reset, inspection, state and status. Session owns save, load and rebuild |
| wants_frame, panicked, world, next_tick | wants and next plus session reads. Session owns poisoning |
| adopt_staged, adopt_staged_supplied, probe_fork, forked_save, commit_staged, save_with_content, reconcile_actions, holding_actions | reload, reload_room, restart, adopt, diagnostic, adopted, budget, probe, actions and holding. Session retains staged game, fork and save |
| HostRecord, kind, name, payload | row and refusal writers, owned bytes released after packet transfer |
| Bridge, new, history, omit, take, bridge_messages, bridge_holding | omit, take, batch, offer, packet, held, retain, message, reader, room, commit and reject. K decodes the canonical omission string, indexes credit and omissions and orders the effects. Host loans pending rows, names and readers and calls the holding codec |
| devices::install, install_with_wheel, rebind, rebind_with_wheel, rows | bindings, wheel and binding. K orders flush, parse and install or rebind. Bindings owns conflicts and configuration |
| devices::key, button, pointer, action, focus, lock, motion, wheel, wheel_scaled, canvas_wheel, virtual_motion | flag, control, device and dispatch. Session performs device requests |
| devices::pad_join, pad_leave, pad_button, pad_axis, pad_resume, Physical, keys, actions, buttons, pads | physical, control and buttons. K requests each row and pad bit in order. Data supplies decoded fields, session owns held controls |
| panic::claim, panic_message, panic_len | hook, claim, receipt and sink. K selects atomic, lock and payload requests and bounds text and typed writes. Host installs the hook |
| schema::render, print, Bridge, new, publication, message_in, message_out, render, print | table, validate, namespace, prefix, name, registry, visit, declare, index, payload, shape, page, part, export, scope, key, include, collision, reason and clash. K owns traversal, keyed positions, label escaping and assembly order. Host lends type information and strings and writes stdout |
| calls!, export!, export_looks!, export_pipeline_warmup!, proof_exports!, export_bridge!, export_messages!, export_devices!, export_gamepad!, export_virtual_controls! | compile-time Rust ABI declarations. Session calls as above. start, warmup, message_slot, message_code, abi_len, visible and release choose startup, publication and poison behavior. Scenario owns proof exports |
| canvas2d SEED, ACTIONS, SPRITE, Sprite (x, cell, score), Walk, Game and WebGame impls, replay, main, wasm exports | canvas, register, label, initial, sprite, world, walk, mode, demo and replay. K selects metadata, game and replay steps. Host projects Game and Sim, performs CLI effects and expands Wasm declarations |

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

Run from this directory. Supply LASER, LASER_LEAN_CHECK and the
compiler commit in K_PIN or LASER_PIN. When both pins are present
they must agree. Set CARGO_TARGET_DIR and LASER_CACHE_DIR for reusable
builds. Otherwise the script makes temporary storage. The full run and
benchmark use RUST_TREE or EXACT3_BASE and the pinned RUSTUP_TOOLCHAIN.
Supply EXACT3_PIN for a reference copy without Git metadata. The
runner uses the offline Cargo cache, the wasm32-unknown-unknown target,
Clang with Wasm support, llvm-ar, Python 3 and Node.

```sh
./check.sh
./check.sh k
./check.sh bench
./check.sh audit
```

The full run joins the K sources in sources.order and verifies and
builds them before reading any Rust source. It rebuilds two disposable
Cargo workspaces, checks stock observations against the committed
vectors, tests K on all three builds and Wasm, refuses the seeded faults
in oracle/mutations, compares native float formatting and Unicode,
runs the unchanged Rust tests and both dependents, and compares calls
into release Wasm. Floating results compare NaNs by class and every
other value by bits, including signed zeros. The private empty stamp
marker is an integer storage contract and is checked exactly.

The runner writes `$CARGO_TARGET_DIR/game_web/evidence.json`. The
[committed evidence](evidence.json) is a copy from a Linux x86-64
archive run. Stock and linked builds share no edited sources.
The only modified game/web copy is under the build directory.
The suite linker comes from the active rustc sysroot when available
and otherwise from wasm-ld on PATH. The K-only command needs no Rust tree. It writes k-evidence.json in
the same output directory.

The full run includes one million seeded cases per entry in
[the generator](oracle/generated.rs). Its Rust reference functions are
taken from the pinned source only in scratch. The integrated run then
replays the native callers with one observed K binding at a time
returning early. Each skip must fail a test or change a deterministic
example result. The driver reports a missing binding even if every
remaining call succeeds.

The benchmark prints nine raw paired stamp samples. The independent
audit uses kmutate, verifies all outcomes against the survivor ledger
and writes mutation-audit.tsv under `$CARGO_TARGET_DIR/web_audit`.
The default audit runs the selected vectors with laser test. For a
checked native sweep set WEB_AUDIT_NATIVE=1. This emits the same
assertions as callable functions and checks their status and result
through the Lean-verified library. To examine one source with
CARGO_TARGET_DIR set, run
`bash oracle/audit.sh bytes.lsrk`. To replay the twelve specific changes
from the review, run `python3 -B oracle/reviewer.py`. Each trial runs
in scratch and leaves its log under `$CARGO_TARGET_DIR/web_reviewer`. See [research](research.md) for
limitations and the survivor ledger.

## Scaffolding

Excluded from coverage are 2,538 Rust lines under oracle/adapter and
168 under oracle/canvas, including host bindings, consumer macros and
the constant generator. Only the Canvas2D constants SEED, ACTIONS and
SPRITE use K output at build time. The Rust probes and benchmark in
oracle/*.rs total 721 lines. The Python harness has 933 lines and the
two Node runners have 58. The three oracle K files have 934 lines
including stamp vectors and the standalone formatter. Generated bindings
and tests are build outputs. The 15 local implementation files have
1,302 K lines. The 22 vendor files are unchanged dependency snapshots.
