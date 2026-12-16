# exact-game-derive in Laser K

The public boundary is a declaration, after Rust syntax has been parsed.
K callers supply field and section tables directly. See [EXPORTS.md](EXPORTS.md).
The [shared modules](shared/) provide fixed game/core descriptors,
the Data codec, checked construction and ownership transfer. Copy the
seven files listed in [EXPORTS.md](EXPORTS.md) directly into a game.
The [coverage ledger](coverage.csv) distinguishes structural replay from
operations exercised by real Rust dependents.

| Rust public item | K counterpart | Owner and lifetime |
|---|---|---|
| derive_data / Data::shape, Named, Printed, SavedField | GdrField, gdr_layout, gdr_slot, gdr_id, gdr_print, gdr_variant | K resolves tags, checks declarations, computes identity, layout and inline eligibility. Caller retains immutable declaration and published graph. |
| Data::about | GdrAbout, gdr_about | K validates and projects metadata. Caller owns UTF-8 pool, defaults, units and hints. |
| Data::encode, decode, skip | gdr_calls, gdr_encode, gdr_decode, gdr_skip and game/data graph operations | K walks values, validates fields and reports first refusal and position. Caller supplies storage and publishes only success. Type-specific field implementations remain with their defining crate. |
| components / Component, Stored, Saved, Derived, WrittenBy, Resource, list, Look::until | gdr_section, gdr_bind, gdr_member, gdr_component, gdr_deadline | K assigns groups, indices, class, writer, track membership and deadline. Caller owns list, field bindings and typed rebuild callbacks. |
| assets / handles and ASSETS | gdr_asset_kind, gdr_asset | K computes candidate built-in handles and validates fact ranges. Rust resolves types, custom constructors and source spans. |
| development_commands / DevelopmentCommands::NAME | gdr_commands, gdr_qualified | K checks declaration and qualifies the name. Build supplies module and flags. |
| development_only, development | gdr_development | K selects visibility. Rust cfg removes Rust tokens. |
| look_bytes | gdr_package, gdr_description, gdr_bake | K validates presence, identity and digest. Build owns env, include and static rows. |

Rust keeps proc_macro integration, syn parsing and spans, quote emission,
type resolution, trait implementations and compile-time diagnostics.
In particular the Rust token entry points in lib.rs, assets::expand,
data::derive, list::expand, development::commands and development::only
remain host scaffolding. No K build needs Rust declarations.

## Running the checks

Supply the compiler and build variables from [PORTING.md](../../PORTING.md)
and set RUST_TREE to the pinned Exact3 export, the directory containing
game. Run from this directory. The driver prints its temporary directory
under CARGO_TARGET_DIR and leaves build logs there.

* `./check.sh` compares the vendored K sources, reharvests the Rust
  observations and runs the three native test arms, Lean, the native
  stress stream, Wasm under Node, seeded faults and Cargo integration.
  The final stage compares all five stock asset constructors over
  generated paths, including the rectangle refusal message. It also runs
  the core development test target and the two original look test files
  against the integrated core library.
  It replaces evidence.json only after all gates pass.
* `./check.sh shared` checks a standalone importer against 33 layouts
  from game/core and the committed value and migration vectors. The
  [consumer evidence](oracle/shared-evidence.json) includes the digests
  of exactly the files to copy. `./check.sh shared replay` uses the
  committed shapes without RUST_TREE. The default gate includes this
  consumer as a separate suite.
* `./check.sh replay` uses the committed corpus and needs no Exact3 tree.
  `./check.sh sweep` runs it as freestanding Wasm. `sweep small` selects
  the declaration, build and list cases for mutation testing. `own`
  checks the shared slot, call and path tables, asset kinds and package keys.
* `python3 -B oracle/sweep_key.py verify` checks the live K, vendor,
  scripts, vectors, pin, results and survivor ledger. Both the normal
  check and Rust-free replay run this gate. For a changed target use
  `bash oracle/mutations.sh list` with TMPDIR set to scratch. The
  per-file fast stage runs its fixed vectors before the wider Wasm
  comparison. A surviving edit makes kmutate exit nonzero. Investigate
  each survivor and add coverage or an equivalence explanation before
  publishing the complete set of TSVs with
  `python3 -B oracle/sweep_key.py record "$TMPDIR"`. Regenerate only
  invalidated samples. Each pass uses at most 40 faults and two jobs.
* `./check.sh bench` prints alternating paired samples for the two-track
  deadline reduction. [Raw samples](oracle/bench.csv) include storage
  sizes, checksums and times in nanoseconds.

## Ownership and evidence

The portable path owns tag assignment, graph construction, validation,
field traversal, byte order, default insertion and refusal. All variable
storage is borrowed. The caller provides a declaration table, UTF-8
and default pools, scratch arrays and disjoint destinations. Only the
successful prefix becomes visible. Drop all scratch on failure. Text
events refer to the input loan. The cursor and traversal stack are local.
No Rust crate is needed to build the K library.

The integration driver creates a private game workspace. It substitutes
K calls in the procedural macro bodies and derives against that copy.
It compares the test sources with the originals. A rustc wrapper supplies
the same library to the temporary programs launched by the tests.
The original max-to-min fault switches the ordering of the same K loop.
A separate fault reverses the production comparison in K. No untracked
Look method is inserted, preserving the reference token fixture.

The seven public macro functions and three runtime helpers have separate
controls. In a disposable build the check changes one result after the
actual K call. A healthy adapter must change its emitted tokens or its
runtime observations. It must lose this sensitivity when the result is
replaced with that of the stock macro. The controls are test fixtures only.
The positive build also compares emitted programs against stock Rust.

For Rust consumers, K chooses every encode and decode field operation,
variant lookup and deadline. It edits the shared slot array during
expansion and fills a batch of field calls at runtime. The typed shell calls the selected field
trait and constructs the result. Rust game/data supplies the field I/O,
typed cursor, slot skip and shape constructors. The structural event codec
and saved-schema walker are compared directly with Rust at rung 2. They
cannot call an opaque Rust trait implementation. Built-in asset handles
are constants computed by K during expansion. For a matching spelling rustc resolves a local generic wrapper. Its
inherent constant supplies the K result only for that exact built-in
type. The fallback trait calls the custom named constructor. Aliases
with unrelated spellings retain their own named calls. The stock and
integrated controls include all five shadowed names.

The proc macro receives the explicit overflow setting of its own
rustc invocation through `mode.py`. An omitted flag follows rustc's
default. Both eager field and variant tag increments are checked with
overflow checks and debug assertions varied independently. Long text
travels through bounded ABI calls. The tests force six-byte chunks
for paths, names, Unicode keys and decimal strings.

K reads a pool of fully spelled paths and computes duplicate tracks,
look bindings, component indices and writer choice during expansion.
rustc resolves member types and checks the exhaustive pattern. The Rust
shell emits the marker traits and registration callbacks. The independent
K member check takes already-resolved ordinals. K chooses command
eligibility and the permitted build flag pairs. It uppercases package
keys and parses description digests during rustc expansion. The K-only
gdr_bake checks the included values once provided. Rust controls cfg,
module_path, include files, syntax errors and span formatting. No claim
is made that the whole proc macro runs in K.

## Scaffolding

Outside the adapter the oracle contains 452 Rust, 857 Python, 531 K
test, 15 JavaScript and 16 shell lines. The 765 adapter lines include
418 for the overlay, compiler flag forwarding, bridge and templates.
The other 347 are consumer probes and controls. These physical counts
exclude data files, generated bindings, build outputs, the top-level
assembly and check scripts and the worked Identity client. The shared
directory also has 206 Python generator lines and 140 K test lines.
Generated copies and tests receive no additional port credit.

See [the audit response](AUDIT-RESPONSE.md) for the regressions, the
current sweep and the limits of the integration.
