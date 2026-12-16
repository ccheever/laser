# exact-game-web in Laser K

[Audit response](AUDIT-RESPONSE.md) · [Evidence](evidence.json)

[Coverage](coverage.csv) records seven complete implementations, four
partial implementations, eleven replayed tests and one untouched Wasm
entry. The port still depends on Rust for the consumer macro interface
and open callbacks. All eleven implementation rows use K at runtime.
The complete rows use typed host loans and dependency calls. Their
portable choices, transitions, formatting and failure rules are in K.

## Interface and ownership

Names below omit the `gw_` prefix for web operations. [rows.lsrk](rows.lsrk)
defines ten numeric records used through generated ABI bindings. K
edits these records and disjoint slices on each call. Indexes and lengths use
u32. A failed writer returns all ones and the caller discards the
unpublished region. A trap discards the job. The adapter owns physical
storage across calls. A reader or callback is never reconstructed from
a number in K.

| Rust public interface | K counterpart and owner |
|---|---|
| core, Entry, Reader, Renderer, Unread, KEPT, DeliverySeed, Seed, Capabilities, scenario | dependency reexports, unchanged handles and constants |
| WebGame, producers, renderer, identity, inspect | Rust callbacks under the session guard during make, adopt and state. Renderer and Sim belong to exact-game-session |
| Session, new, shared, set_capabilities | WebItem, WebDrive and WebFrame plus a borrowed session handle. Host holds game, capabilities and callback handles |
| bytes, output, message, code, allocate, message_bytes, done | extent, reserve and status. Rust manages Vec growth, refusal objects and message lifetime. K writes portable outputs |
| stamp, take_stamp, clamped, enqueue_deferred, flush_queued, input | stamp, consume, input, event, enqueue, prepare, drive and suffix. K decodes input, writes rows, selects the next request and compacts the suffix. Host lends byte buffers and open callback handles |
| make, make_supplied, supply | seed, reset and word. Origin and content calls go to session |
| attach, resize, detach, looks | view, size and look. K checks LookPart wire and diagnostics. Rust materializes the private dependency value on success and calls the installer |
| live, advance, clock | live, time, due, dispatch, waiting, turn, effect and clock. Session reports due ticks, K schedules, counts clamps and writes the receipt |
| reader, take, seed_delivery, hold, rewind, confirm | reset and status. Rust forwards reader and rollback requests. Session owns checkpoint and reader |
| encode, frame, frame_with, report, arena_len, staged | effect, encode and stage. K reads projected commands, sets WebFrame fields and invokes the GPU K encoder. Host dispatches the post hook and publishes the byte loan |
| hash, save, load, load_supplied, rebuild, state | effect, gd_hex16, reset, inspection, state and status. Session owns save, load and rebuild |
| wants_frame, panicked, world, next_tick | wants and next plus session reads. Session owns poisoning |
| adopt_staged, adopt_staged_supplied, probe_fork, forked_save, commit_staged, save_with_content, reconcile_actions, holding_actions | reload, header, lines, marker, piece, reload_room, restart, adopt, diagnostic, adopted, budget, probe, actions and holding. Session retains staged game, fork and save |
| HostRecord, kind, name, payload | WebHost, store, row and refusal writers. Rust exposes the public Data type |
| Bridge, new, history, omit, take, bridge_messages, bridge_holding | omit, take, batch, offer, drain, held, retain, message, reader and snapshot. K stores pending rows, edits credit and retry state, serializes packets and writes holding samples. Rust lends publication readers and deferred string handles |
| devices::install, install_with_wheel, rebind, rebind_with_wheel, rows | bindings, wheel and binding. K orders flush, parse and install or rebind. Bindings owns conflicts and configuration |
| devices::key, button, pointer, action, focus, lock, motion, wheel, wheel_scaled, canvas_wheel, virtual_motion | flag, signal, control, device and drive. K queues tagged requests. Session performs device calls |
| devices::pad_join, pad_leave, pad_button, pad_axis, pad_resume, Physical, keys, actions, buttons, pads | sample, physical, control and buttons. K decodes Physical and expands pad masks into WebControl rows. Rust exposes the public Data declaration and session owns held controls |
| panic::claim, panic_message, panic_len | hook, claim, receipt and sink. K selects atomic, lock and payload requests and bounds text and typed writes. Host installs the hook |
| schema::render, print, Bridge, new, publication, message_in, message_out, render, print | table, validate, namespace, prefix, name, registry, visit, declare, index, segment, seek, compare, payload, shape, page, part, export, scope, key, include, collision, reason and clash. K owns traversal, keyed positions, label escaping and assembly order. Host lends type information and strings and writes stdout |
| calls!, export!, export_looks!, export_pipeline_warmup!, proof_exports!, export_bridge!, export_messages!, export_devices!, export_gamepad!, export_virtual_controls! | compile-time Rust ABI declarations. Session calls as above. start, warmup, message_slot, message_code, public and release choose startup, publication and poison behavior. Scenario owns proof exports |
| canvas2d SEED, ACTIONS, SPRITE, Sprite (x, cell, score), Walk, Game and WebGame impls, replay, main, wasm exports | canvas, register, label, initial, sprite, world, walk, mode, demo and replay. K selects metadata, game and replay steps. Host projects Game and Sim, performs CLI effects and expands Wasm declarations |

## Storage contracts

* The stamp slot holds raw f64 bits. Consuming it at the
  single-threaded call boundary replaces it with the absent sentinel.
  Order is a stable permutation over WebItem slots. A WebDrive stores
  ticks run, consumed slots, clamps and the current index. It charges delivery before
  issuing it, including on refusal, and commits an advance only after
  success. The host drops the consumed prefix and retains the suffix.
* K stores pending WebHost offsets into a byte pool with space for
  replacement refusal data. Each held entry is a little-endian payload length and name length
  followed by UTF-8 bytes. The same layout stores omission membership.
  Packet planning charges encoded value bytes only on acceptance and
  limits a transfer to 65,536 bytes including the count. An epoch change
  drops the previous snapshot. Only names wait for room after aggregate
  refusal. The next reader loan supplies fresh values.
* The panic buffer has 1,024 bytes. The low 16 bits hold length and bit
  16 locks further writes after truncation. Typed overflow resets to
  E0002. The instance owns the hook and serializes access.
* Reload and schema fields use 4,096-byte loans. K reads the length
  and seed separately for large adoption inputs. The action scanner
  returns absolute u64 ranges, preserving partial lines and CRLF.
  K templates select the fields and punctuation for streamed output.
  The host grows a single result and never passes the cumulative size
  back as a slice length. Rust keeps the five diagnostic bytes for the
  static lifetime of the public reload code.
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
Clang with Wasm bulk memory support, llvm-ar, Python 3 and Node.
Keep the checkout’s `../../base/snapshot` directory alongside the port.
Both builds compare vendored base files with the latest publication.

```sh
./check.sh
./check.sh k
./check.sh bench
./check.sh audit
```

The production build combines the consumers in sources.order and
imports their shared declarations from rows.lsrk. The test and mutation
units inline those same declarations to expose private operations.
The build verifies both targets before reading Rust source. It rebuilds two disposable
Cargo workspaces, checks stock observations against the committed
vectors, tests K on all three builds and Wasm, refuses the seeded faults
in oracle/mutations, compares native float formatting and Unicode,
runs the unchanged Rust tests and both dependents, and compares calls
into release Wasm. The generated comparisons check decoded axes and
accepted clock values by bits, including signed zeros. Stamp replay
compares absence by NaN class and checks the private storage marker
as an exact integer.

The runner writes `$CARGO_TARGET_DIR/game_web/evidence.json`. The
[committed evidence](evidence.json) is a copy from a Linux x86-64
archive run. Stock and linked builds share no edited sources.
All modified game/web copies are under the build directory.
The suite linker comes from the active rustc sysroot when available
and otherwise from wasm-ld on PATH. The K-only command needs no Rust tree. It writes k-evidence.json in
the same output directory.

The full run includes one million seeded cases per path for 23 paths
in [the generator](oracle/generated.rs). Its Rust reference functions
come from the pinned tree in scratch. After observing the native callers
the driver replays each direct binding twice, once skipping K and once
altering the successful return value or an edited field. An unchanged
result across all callers fails the check. For reconciliation it also
requires the exact stock output for a different player. See
[the audit response](AUDIT-RESPONSE.md) for the discarded-answer probe.

The benchmark prints nine raw paired stamp samples. The full check
verifies the sweep fingerprints in [mutation-audit.tsv](mutation-audit.tsv).
The separate audit command regenerates that ledger under
`$CARGO_TARGET_DIR/web_audit`. It runs kmutate with at most 40 faults and
two jobs per file, using the checked native replay first and laser test
on survivors. The selection follows transitive calls from the committed
tests. The hash includes the selected tests and K bodies, vector files,
scripts, compiler, shared records and vendored sources. rows.lsrk
contains only declarations.

To refresh a changed source, run `bash oracle/audit.sh names.lsrk`
with CARGO_TARGET_DIR set. Once all trials are present in that output
directory, run `python3 -B oracle/review.py` to validate the results
against mutation-survivors.tsv and write a fresh ledger. The command
`python3 -B oracle/review.py --verify` checks the committed ledger without
running faults. The earlier twelve review changes can be replayed with
`python3 -B oracle/reviewer.py`. The current fourteen are included in
the named faults in the main check.

## Scaffolding

The 22 local implementation and declaration files total 1,892 K lines.
The 24 files under vendor are unchanged dependency snapshots.
The following scaffolding is excluded from coverage.

| Location | Lines | Role |
|---|---:|---|
| oracle/adapter/*.rs | 2,975 | Host bindings, projections, public types and consumer macros |
| oracle/canvas/*.rs | 168 | Example adapter and generator for SEED, ACTIONS and SPRITE |
| oracle/*.rs | 1,204 | Rust probes and benchmark |
| oracle/*.py | 1,139 | Assembly, generation, replay, checks and mutation drivers |
| oracle/*.mjs and oracle/*.c | 59 and 27 | Node runners and invalid loan probes |
| oracle/*.lsrk | 1,457 | Private tests, stamp vectors and standalone formatter |
| check.sh and oracle/*.sh | 51 | Drivers and Wasm compiler flags |

Generated ABI bindings, projected GPU type declarations and generated
tests are build outputs. Only the three Canvas2D constants use K values
at build time.
