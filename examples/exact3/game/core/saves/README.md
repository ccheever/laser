# exact-game-core saves

This experimental library owns save framing, inspection, digest folding,
continuation selection, migration reporting and adoption decisions.
The [coverage ledger](coverage.csv) and [audit response](AUDIT-RESPONSE.md) describe the tested paths and remaining limits.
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
| Entry, shape, Parsed, read, read_registered | catalog, materialize, stream | For a single-slice input K owns wire order, tags, ranges, compact validation, section reads, registered content lookup, work and refusal. Rust materializes typed Shape and Cow values and reads larger frames as described below. |
| SaveHeader (identity, content, description, tick, seed, arguments) | GcSavesParsed and entry table | K returns ranges. Rust projects the public header and typed description. |
| Registration and expected argument shape | registered | K matches the retained list summaries, rate and page size to the compiled layout and emits its wire shape. Rust owns open registrations, typed members and build metadata. |
| Primitive Args | scalar, scalar_bytes | Unit, bool, u32, u64, f32 and f64 use the concrete scalar codec. Typed Rust doors bind it by type. The adapter translates decoded words and error labels. |
| Pending events and held moves and contacts | events, anchors, arguments | K decodes and copies the two active directories with batch-local payload spans. Events validates the input. The ordered argument rows retain ticks and offsets into that batch. K frames primary and held contacts in order. Rust projects private pending fields and installs the typed result. |
| Detached InHierarchy column | members | K selects parented entities from the Links pass in order. Rust installs those rows. Tree still owns pose and matrix frames and game code handles other callbacks. |
| Current and setup Args, pending arguments | words, queue | K owns little-endian words, ordered insertion, pause extraction and the live queue prefix for fixed layouts through eight bytes. Rust materializes game values and handles wider or evolving layouts. |
| Packed ordinary resources | value, unpack, resource | K stages owned bytes, presence and sequence length. Rust lends fixed record or byte sequence data, materializes typed values and installs the detached world. Table, Seen and Blob use shared decode and clone operations. |
| Content maker and sealed roots | root, content | K prepares the supplied Blob table with its pending rows and checks the Blob from its immutable source after resolution and reads the sealed digest after releasing the live claim. The closed maker also runs with explicit setup arguments in tests. Rust retains open resolvers, computed closures and installation. |
| ResourceEntry.shape and about | registered_shape | K returns registered shape bytes and short names for the three closed bodies. Rust projects a Shape with the original field names. |
| Capability save, load and checkpoint | hooks, loaded, claim | K checks the registered slot and word loan for six closed bodies, omits stateless bodies and restores each accepted word to its registration slot. Rust lends and materializes private states through the game callbacks. |
| Boundary after load | observe | A fresh probe and tick arena run after rebuild with the store frozen. The Rust hook owns any private log, write attempt or panic. |
| Column encoding and decoding | column | The shared kind provider sets the scalar page layout. K stages each contiguous part of a run in a private byte page, installs scalar rows, pins the directory and reads the restored version. Store retains the allocator, typed page and final installation. |
| Wire, Plan::finish and row conversion | wire, convert | K declares the current record separately from the saved graph, returns skip fields and converts flat records with up to eight integer or boolean fields. Rust applies typed defaults, game steps and compound conversions. |
| Data resource values | typed | K walks paired reader and writer cursors on fixed-width field events. Game callbacks supply and materialize the typed values. |
| AdoptRefusal from decode or content | fragment | K retains a typed diagnostic and its backing bytes through projection. Rust lends the content sentence, converts the final reason to String and keeps nested content and wide offsets. |
| Sim::identity_of | identify, head | K reads only the first 28 bytes. |
| Sim::inspect, inspect_capsule | catalog, input | K selects sections and validates input policy via Events. The public inspector consumes K error details directly. Typed loads still materialize Pending through Rust. |
| Sim::hash, hash_uncached | digest | K folds roots, pending bytes, held moves and capabilities in canonical order. Store and resources still provide cached or uncached roots. |
| Sim::save, save_uncompressed, save_retained | write, emit | Within the single-slice limit K stages all sections, tags, packing, omissions and capability frames. The game encodes typed values. Delivery owns the block codec. |
| Sim::load, load_with, load_calls | select, catalog, classes, input, rate, slot, restore, bind, content_digest | K admits the frame, binds named capabilities to payloads, applies the computed-content exemption and requests detached restore operations in order. Rust invokes game-specific hooks, reconstructs the world, checks links, settles wider or evolving queued values and rebuilds. |
| Sim::load_seeded, load_hier_seeded | same admission steps | World and Tree still supply the Rust fault providers. |
| assemble_autosave, compact_save | gc_assemble_autosave and gc_compact_save reserved by Archives | No local implementation of Archive functions. |
| AutosaveDelta, AutosaveError, AutosaveStats, AutosaveTracker, FrozenSnapshot, BackgroundSaver, SaverStatus | Archives group reexports | Archives owns durable roots, queue and pins. |
| LoadHook, Registration::continues, continues_chain | register, routes, flatten, hops, diagnostic, check_hook, select, prepared | K checks conflicts, cycles and missing hops, selects paths and report mode, publishes the prepared identity and renders registration errors. K commits identity pairs and operation ranges. Rust retains the typed callbacks and handles open shape evolution. |
| Registration::accepts_identity, continued_identities, continuation_target | decide, listed | K lists even invalid declarations in order. Rust lends pair storage and exposes the iterator. |
| Registration::migration_seeded | prepare fault selector | Rust retains registration and fault injection for typed steps. |
| Sim::identity_acceptance, accepts_identity | decide | Rust exposes the optional function and forwards registered queries. |
| Sim::load_migration_work, load_reported, load_reported_with | registered, plan, begin, argument, finish, prepare, rewrite, change, field, nested, removed, defaulted, arrange, write | K prepares scalar current, setup and queued values on closed paths, selects steps and resource slots, orders and frames the actual payloads with Data gd_sort, accumulates counts and writes the new frame. Rust supplies typed transforms, shape evolution, column rewrite, recursive traversal and construction. |
| AdoptRefusal (reason, saved_identity, identity_changed), Display | step, adopt, refusal | K selects the borrowed error or formats identity rejection and sets both identity flags. Display writes the selected reason verbatim. |
| AdoptOutcome (Continued, Restored, Restarted), as_str, refusal, report | outcome, label, payload | K selects the result tag and payload loan. Each as_str call runs label. Rust maps the returned bytes to a static string without retaining a cache. Const callers remain unsupported. |
| Sim::adopt_save | candidate, transfer, step, adopt, outcome, description | K retains the parsed identity and orders inspect, register, load, describe and selects the terminal result. K constructs Data nodes and encodes the saved and current descriptions. K takes a single detached simulation ticket and publishes retained changes. Rust owns the live object behind that ticket. The richer authoring metadata is absent from both Sim descriptions. |
| LoadWork (order, removed, scan_order, scan_removed) | parse, removed | K performs and counts comparisons, including both seeded scans. Test cells store counts. |

The adapter checks host counts through `gc_saves_fits` before conversion
and preserves the Rust length panic on writes. Identity lookup lends K at most the
first 28 bytes at every size. A complete save can exceed u32::MAX
even though each length field fits. K reads length-prefixed bodies across two loans at a u64 position.
Rust reads wide metadata and validates the wide pending batch.
K owns the header in both paths. The generated binding checks every
slice length before the ABI call. The writer also requires the output
buffer and its scratch loans to fit that limit. Public decoder offsets
retain all 64 bits.
A parser table uses three u32 offsets per entry, in column, resource
and capability order. A successful entry selects its header, end of
metadata and length-prefixed body. Codes 12 and 13 request more table
or shape storage. Code 14 requests directory space. The standalone inspection entry composes the parser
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
offline Cargo, Python 3.9 or later, Node and the game's pinned Bun.
The Bun executable comes from PATH, a BUN override or the versioned
installation described by the Rust tree's packageManager pin.

- `./check.sh build` verifies and builds native64 and wasm32 without Rust.
- `./check.sh differential` also harvests and compares seven tables, runs
  three-arm replay, executes Wasm and checks named mutations. It compares
  generated saves against the stock API until a million rewrites pass. It writes
  differential.json to the printed scratch directory.
- `./check.sh` additionally runs the unmodified core and Drift tests
  against the static library in a scratch copy, compares adoption traces,
  checks the release build, tests an early return at each used ABI entry,
  and changes a successful reply or output buffer at each entry.
  [The two-resource fixture](oracle/decisions.rs) compares stock Rust
  with the adapter before testing twelve precise substitutions. [The registered content
  fixture](oracle/published.rs) also checks the returned shape, resource,
  prepared identity, contact and digest against a stock save and load.
  Admission errors must select the requested ID, name and class.
  Inspection, loaded tick, restored values and hash each have independent
  predictions in [results.py](oracle/adapter/results.py). Other controls
  check public transcripts, exact byte differences or one named Rust test.
  Separate controls isolate both registration and evolution calls
  during migration. The check verifies their effects and writes
  `evidence.json` in the printed results directory. The [committed
  receipt](evidence.json) is compared on every full run. Portable inputs,
  pins, Lean counts, vector results and adapter controls must agree.
  Rust suite totals are compared on the same OS and architecture.
  Native binaries, link outputs and the first traced caller can vary.
  The command also builds eleven
  save-check test files directly. Additional probes compare a debug
  migration report and candidate hash, the public diagnostics and
  output buffers one byte too short. The Guide file needs the native audio
  development package. Drift is the complete dependent suite.
- `./check.sh refresh` runs all the same stages to generate a candidate
  receipt after a compiler, source or test change. It omits only the
  comparison with the previous receipt. Review it in scratch and copy
  it explicitly before running the default command. No check mode
  updates tracked files.
- `./check.sh harvest` leaves the Rust tables in the results directory.
- `bash oracle/mutate.sh` builds the checked interpreter from this checkout,
  applies kmutate to each file in [join](join), and checks the results
  against [the equivalence table](mutation-survivors.tsv). It runs
  separately from the full three-arm comparison.
- `./check.sh bench` prints raw paired identity-reader times and peak RSS.

The [loan and transfer sample](mutation-loans.tsv) covers stream,
claims, register, prepared and transfer. It adds 191 mutations to the
earlier results. For these five files the [test selector](oracle/reduced.py)
keeps the transitive source of each isolated mutation test. The complete
replay also exercises the original listing, description and adoption
provider fixtures.

The [published provider sample](mutation-published.tsv) covers catalog,
roots, columns, continuation and candidate. Its column results replace
the earlier column sample. The other four detached samples remain active.
The [detached provider sample](mutation-detached.tsv) covers hooks,
columns, graphs, transforms and fragments on 3214567e. It records
forty edits per file. The driver imports the original shared sources in
scratch. The production join includes each implementation once.

The [next provider sample](mutation-providers.tsv) covers active.lsrk,
scalar.lsrk and directories.lsrk on 3214567e. The [import script](oracle/imports.sh)
uses the lead’s Game Data siblings. It runs each of these consumers
under native parity and Wasm.

The [shared provider sample](mutation-shared.tsv) covers staging.lsrk
on 3214567e. The [import driver](oracle/imports.lsrk) binds the
published argument and payload modules from their original files.
The full check runs five tests on these imports through native parity
and WebAssembly, then exercises the same bodies in the production join.

[Update 6](research.md) added three K sources. The
[Update 6 sample](mutation-update6.tsv) covers those three with compiler
335a4d45. The [earlier sample](mutation-audit.tsv) covers the unchanged
sources on 91ed8193. [The manifest](mutation-inputs.json) records
the compiler pin and SHA-256 digests for each sample. Historical
inputs are differences from the checked checkout. The verifier
reconstructs each snapshot's fingerprint, checks the current source
and vectors and checks every recorded survivor. No Git checkout or
new sweep is required for verification.

For a changed implementation or replay vector, build the fast
interpreter once. For example, to test arrange.lsrk from this directory,

```bash
export SAVES_CORE="$(cd .. && pwd -P)" PYTHONDONTWRITEBYTECODE=1
out=$(mktemp -d "$CARGO_TARGET_DIR/arrange.XXXXXXXX")
bash oracle/pilot.sh "$out"
export SAVES_PILOT="$out/pilot"
kmutate arrange.lsrk --root . --max 40 --jobs 2 \
  --fast 'bash oracle/mutant.sh arrange' \
  --run 'env -u SAVES_PILOT bash oracle/mutant.sh arrange' --out "$out/arrange.tsv"
```

The [group plan](../PLAN.md) determines the production order. The shared
providers, base, reader, Events, Tree index and History Data wire helpers precede
[join](join). The group has 1,976 K lines including the two Data
record projections, plus 217 unchanged
vendored Data lines. The oracle has 4,948 lines of scripts, Rust and K tests,
excluding generated tables. The adapter has 2,610 lines of code. Neither count
contributes to the K port. See [research](research.md) for failure history,
the mutation sample and the performance baseline.
