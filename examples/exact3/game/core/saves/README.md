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
| LoadError, From DecodeError, Display, Error | GcSavesParsed status, position, reason and detail | message formats wire errors and save-specific payloads. Other errors delegate to the registration, content and Data providers. |
| Entry, shape, Parsed, read, read_registered | parse | K owns wire order, tags, ranges, compact validation, work and refusal. Rust materializes typed Shape and Cow values. |
| SaveHeader (identity, content, description, tick, seed, arguments) | GcSavesParsed and entry table | K returns ranges. Rust projects the public header and typed description. |
| Sim::identity_of | head | K reads only the first 28 bytes. |
| Sim::inspect, inspect_capsule | inspect, parse, input | K selects sections and validates input policy via Events. The public inspector consumes K error details directly. Typed loads still materialize Pending through Rust. |
| Sim::hash, hash_uncached | digest | K folds roots, pending bytes, held moves and capabilities in canonical order. Store and resources still provide cached or uncached roots. |
| Sim::save, save_uncompressed, save_retained | write | K stages all sections, tags, packing, omissions and capability frames. The game encodes typed values. Delivery owns the block codec. |
| Sim::load, load_with, load_calls | parse, classes, input, rate, slot, restore, name, check_digest | K admits the frame and requests detached restore operations in order. Rust invokes game-specific hooks, reconstructs the world, checks links, settles queued values and rebuilds. |
| Sim::load_seeded, load_hier_seeded | same admission steps | World and Tree still supply the Rust fault providers. |
| assemble_autosave, compact_save | gc_assemble_autosave and gc_compact_save reserved by Archives | No local implementation of Archive functions. |
| AutosaveDelta, AutosaveError, AutosaveStats, AutosaveTracker, FrozenSnapshot, BackgroundSaver, SaverStatus | Archives group reexports | Archives owns durable roots, queue and pins. |
| LoadHook, Registration::continues, continues_chain | direct, routes, flatten, hops, diagnostic | K checks conflicts, cycles and missing hops, selects typed pairs and renders registration errors. Rust stores declarations and evaluates shape evolution. |
| Registration::accepts_identity, continued_identities, continuation_target | accepts, target and ordered paths | Registration retains path storage and exposes the Rust iterator. |
| Registration::migration_seeded | prepare fault selector | Rust retains registration and fault injection for typed steps. |
| Sim::identity_acceptance, accepts_identity | accepts | Rust exposes the optional function and forwards registered queries. |
| Sim::load_migration_work, load_reported, load_reported_with | plan, prepare, rewrite, change, field, nested, removed, defaulted, write | K selects steps and actions, accumulates counts via Data and writes the new frame. Rust supplies transform dispatch, shape evolution, column rewrite, recursive traversal, sorting and construction. |
| AdoptRefusal (reason, saved_identity, identity_changed), Display | step, adopt, refusal | K selects the borrowed error or formats identity rejection and sets both identity flags. Display writes the selected reason verbatim. |
| AdoptOutcome (Continued, Restored, Restarted), as_str, refusal, report | outcome, label, payload | K selects the result tag and payload loan. Each as_str call runs label. The adapter interns its output for the static reference. Const callers remain unsupported. |
| Sim::adopt_save | step, adopt, outcome | K orders inspect, register, load, describe and selects the terminal result. The Rust driver encodes the typed description and lends canonical Data fields and report rows and holds the candidate until K accepts or refuses. |
| LoadWork (order, removed, scan_order, scan_removed) | parse, removed | K performs and counts comparisons, including both seeded scans. Test cells store counts. |

The adapter checks host counts through `gc_saves_fits` before conversion
and preserves the Rust length panic on writes. Oversized read loans
produce a length refusal. The generated binding also checks every slice
length before the ABI call. Public decoder offsets retain all 64 bits.
A parser table uses three u32 offsets per entry, in column, resource
and capability order. A successful entry selects its header, end of
metadata and length-prefixed body. Codes 12 and 13 request more table
or shape storage. The standalone inspection entry composes the parser
and input gate. Inspection failures inside pending input carry the offset relative to
that section and the failed tag when applicable. For migration, the detached report uses
six words per record and five per field. Rows become visible only after
the rewritten save succeeds. See [NOTES](NOTES.md) for shared dependencies.

## Checks

Use the port environment with RUST_TREE pointing at the pinned checkout.
It defaults to EXACT3_BASE. The build needs LASER and LASER_LEAN_CHECK.
Unset target and cache paths receive temporary directories. Set K_PIN
and supply KPORT with the pin files, or use
COMPILER_PIN and EXACT3_PIN. The full check uses the pinned Rust toolchain,
offline Cargo, Python 3.10 or later, Node and the game's pinned Bun.
The Bun executable comes from PATH, a BUN override or the versioned
installation described by the Rust tree's packageManager pin.

- `./check.sh build` verifies and builds native64 and wasm32 without Rust.
- `./check.sh differential` also harvests and compares seven tables, runs
  three-arm replay, executes Wasm and checks named mutations. It compares
  generated saves against the stock API until a million rewrites pass. It writes
  differential.json to the printed scratch directory.
- `./check.sh` additionally runs the unmodified core and Drift tests
  against the static library in a scratch copy, compares adoption traces,
  rejects a separate early return at every used ABI entry and writes
  `evidence.json` in the printed results directory. The [committed
  receipt](evidence.json) is copied only after reviewing a passing run.
  The command also builds eleven
  save-check test files directly. Additional probes compare a debug
  migration report and candidate hash, the public diagnostics and
  output buffers one byte too short. The Guide file needs the native audio
  development package. Drift is the complete dependent suite.
- `./check.sh harvest` leaves the Rust tables in the results directory.
- `bash oracle/mutate.sh` builds the checked interpreter from this checkout,
  applies kmutate to each file in [join](join), and checks the results
  against [the equivalence table](mutation-survivors.tsv). It runs
  separately from the full three-arm comparison.
- `./check.sh bench` prints raw paired identity-reader times and peak RSS.

The [group plan](../PLAN.md) determines the production order. The shared
base, reader, Events, Tree index and History Data wire helpers precede
[join](join). The group has 972 K lines including the two Data
record projections, plus 217 unchanged
vendored Data lines. The oracle has 2,409 lines of scripts, Rust and K tests,
excluding generated tables. The adapter has 1,148 lines. Neither count
contributes to the K port. See [research](research.md) for failure history,
the mutation sample and the performance baseline.
