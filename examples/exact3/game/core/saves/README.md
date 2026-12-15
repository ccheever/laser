# exact-game-core saves

This experimental library owns save framing, inspection, digest folding,
continuation selection, migration reporting and adoption decisions.
Use the [coverage ledger](coverage.csv) for the scope of each claim.
The production library builds independently of Rust. To run the original
games, the [adapter](oracle/adapter) still needs their Rust types and
the existing simulation owners. Keep shipping Rust.

## Interface and ownership

Function names omit the `gc_saves_` prefix. Each loan ends on return.
The caller supplies unaliased scratch, keeps successful ranges paired
with their backing bytes and discards unpublished buffers on refusal or
trap. A typed load still needs a detached World. History alone may
publish the candidate and release the old capture.

| Rust surface | K counterpart | Boundary |
|---|---|---|
| LoadError, From DecodeError, Display, Error | GcSavesParsed status, position, reason and detail | K selects reader errors. The host renders them and retains typed load and registration errors. |
| Entry, shape, Parsed, read, read_registered | parse | K owns wire order, tags, ranges, compact validation, work and refusal. Rust materializes typed Shape and Cow values. |
| SaveHeader (identity, content, description, tick, seed, arguments) | GcSavesParsed and entry table | K returns ranges. Rust projects the public header and typed description. |
| Sim::identity_of | head | K reads only the first 28 bytes. |
| Sim::inspect, inspect_capsule | inspect, parse, input | K selects sections and validates input policy via Events. The adapter also invokes Pending::read for typed decoding. |
| Sim::hash, hash_uncached | digest | K folds roots, pending bytes, held moves and capabilities in canonical order. Store and resources still provide cached or uncached roots. |
| Sim::save, save_uncompressed, save_retained | write | K stages all sections, tags, packing, omissions and capability frames. The game encodes typed values. Delivery owns the block codec. |
| Sim::load, load_with, load_calls | parse, classes, input, rate, slot, check_digest | K handles these admission steps. Rust invokes game-specific hooks, reconstructs the world, checks links, settles queued values and rebuilds. |
| Sim::load_seeded, load_hier_seeded | same admission steps | World and Tree still supply the Rust fault providers. |
| assemble_autosave, compact_save | gc_assemble_autosave and gc_compact_save reserved by Archives | No local implementation of Archive functions. |
| AutosaveDelta, AutosaveError, AutosaveStats, AutosaveTracker, FrozenSnapshot, BackgroundSaver, SaverStatus | Archives group reexports | Archives owns durable roots, queue and pins. |
| LoadHook, Registration::continues, continues_chain | direct, routes, flatten | K checks identities, conflicts, cycles and missing hops. Rust stores declarations and verifies typed shape transitions. |
| Registration::accepts_identity, continued_identities, continuation_target | accepts, target and ordered paths | Registration retains path storage and exposes the Rust iterator. |
| Registration::migration_seeded | prepare fault selector | Rust retains registration and fault injection for typed steps. |
| Sim::identity_acceptance, accepts_identity | accepts | Rust exposes the optional function and forwards registered queries. |
| Sim::load_migration_work, load_reported, load_reported_with | plan, prepare, change, field, nested, removed, defaulted, write | K selects steps and actions, accumulates counts via Data and writes the new frame. Rust supplies transform dispatch, shape evolution, column rewrite, recursive traversal, sorting and construction. |
| AdoptRefusal (reason, saved_identity, identity_changed), Display | adopt, refusal | K selects flags and formats identity rejection. Rust retains other error strings and displays the reason. |
| AdoptOutcome (Continued, Restored, Restarted), as_str, refusal, report | outcome, label | K classifies outcomes. The label entry has differential coverage. Rust retains const labels and payload projections at integration. |
| Sim::adopt_save | adopt, outcome | K directs admission and classifies canonical descriptions and change counts. Rust transports the descriptions, invokes the typed loader and holds the candidate. |
| LoadWork (order, removed, scan_order, scan_removed) | parse, removed | K performs and counts comparisons, including both seeded scans. Test cells store counts. |

A parser table uses three u32 offsets per entry, in column, resource
and capability order. A successful entry selects its header, end of
metadata and length-prefixed body. Codes 12 and 13 request more table
or shape storage. The standalone inspection entry composes the parser
and input gate. Integrated calls use those two entries separately to
preserve typed decoder errors. For migration, the detached report uses
six words per record and five per field. Rows become visible only after
the rewritten save succeeds. See [NOTES](NOTES.md) for shared dependencies.

## Checks

Use the port environment with RUST_TREE pointing at the pinned checkout.
The build needs LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and
CARGO_TARGET_DIR. Set K_PIN and supply KPORT with the pin files, or use
COMPILER_PIN and EXACT3_PIN. The full check uses the pinned Rust toolchain,
offline Cargo, Python, Node and the game's pinned Bun.

- `./check.sh build` verifies and builds native64 and wasm32 without Rust.
- `./check.sh differential` also harvests and compares seven tables, runs
  three-arm replay, executes Wasm and checks named mutations. It writes
  differential.json to the printed scratch directory.
- `./check.sh` additionally runs the unmodified core and Drift tests
  against the static library in a scratch copy, compares adoption traces
  and writes [evidence.json](evidence.json). It also builds eleven
  save-check test files directly. The Guide file needs the native audio
  development package. Drift is the complete dependent suite.
- `./check.sh bench` prints raw paired identity-reader times and peak RSS.

The [group plan](../PLAN.md) determines the production order. The shared
base, reader, Events and Tree index precede [join](join). The group has
670 K lines including the two Data record projections, plus 217 unchanged
vendored Data lines. The oracle has 1,057 lines of scripts, Rust and K tests,
excluding generated tables. The adapter has 694 lines. Neither count
contributes to the K port. See [research](research.md) for failure history,
the mutation sample and the performance baseline.
