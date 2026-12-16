# Grant diagnostics

## Interface and ownership

| Rust item | K entry or representation | Owner |
|---|---|---|
| `grants::kept_names` (also `kept_secret_names`) | `cli_grants_check` in kept mode, then `cli_kept_names` | K selects the source, validates the whole grant and commits the ordered name ranges. |
| `grants::check` | `cli_grants_check`, `cli_grant_collect`, `cli_grant_path`, `cli_grant_order`, `cli_child_import`, `cli_grant_metadata`, `cli_grant_uses`, `cli_grant_schedule`, `cli_grant_publish` | K advances the directory and read cursors, chooses warnings and publishes one diagnostic batch. |
| `grants::source_use` | `cli_grant_walk` and `cli_source_use` | K owns the traversal stack and picks the first one-based span handle. Zero means absent. |
| `literals::Lit` with `text`, `joined`, `grant` | Four u32 words per literal | K writes the byte bounds and flags into a synchronous loan. The caller retains the source. |
| `literals::literals` | `cli_literals` | K owns the scalar and offset cursors, parenthesis and substitution stacks and result length. |
| `literals::decode_grant` | `cli_decode_grant` | K owns escape validation and decoded byte count. |
| `literals::keys` | `cli_grant_keys` | K publishes ordered ranges or an uncertain result. |

Each call starts with fresh state. The adapter holds the backing allocations,
paths, handles and original syntax while K runs. On a trap the adapter
discards temporary storage. It copies successful values before releasing
the loans. The account cases are executable tests with no public API.

## Reader boundary

The lexer borrows valid UTF-8 bytes and publishes literal ranges in declaration
order. Each CliLit row on this boundary is start, exclusive end, joined, grant.
The first two words represent a borrowed string. Offsets and stacks use at
most one entry per input byte plus the final offset. No caller decides which
literal counts as a grant. The adaptation copies returned text into the
original String fields before dropping the source.

The keys reader loans byte ranges in the concatenated literals, preserving
duplicates. The escape decoder writes UTF-8. Each function returns its
output length in elements. Minus one is a short loan, minus two is the
original reader's None and minus three rejects malformed input ranges or
encoding. The escape decoder treats invalid input bytes as None. The
adapter works on Rust str and supplies complete buffers.

The harness copies the six original tests to scratch, records their lexer
inputs and calls the original Rust on those inputs. The integration overlay
keeps all test bytes. Additional vectors exercise keyword and macro boundaries,
malformed attributes, escapes, Unicode and unwritten keys. The seeded driver
compares all three readers separately and checks their rejection paths. The
same lexer cases are used to mutate tokens and keywords through the public
lexer. The two helper modules are private to the group.

## Application boundary

The K entry cli_grants_check handles app eligibility, source traversal,
directory exclusions, read cancellation and the two ordered passes over
files. The host opens and advances directory handles at slots selected by K
and performs requested reads, metadata calls and path joins. It follows the original Unix path conventions.
On request 11, `cli_grant_path` allocates the next file ID, writes the
Unix path bytes and its start and length, and commits the two cursor words.
No second list of PathBufs survives in the host. A short byte or range
loan leaves the visible prefix unchanged. `cli_grant_order` sorts the IDs
by component. Reads and diagnostic paths borrow the indexed bytes. cli_kept_names
selects a single initializer and runs the seam and grants parsers, preserving
duplicates and withholding every name on refusal.

The scratch dependency join selects reachable declarations from the vendored
seam, grants, plan analysis and contract lower snapshots. It uses the common
base text module. The K metadata reader calls the same Value reader as agent,
including duplicate replacement. Rust serializes syntax as roots followed by each row’s children.
cli_grant_walk uses an arena stack to recover the exact pre-order of
nested statement bodies and both sides of branches. K performs source lookups
and selects a first MIDI use and distinct module requirements. cli_grant_schedule
selects a one-based table ID by exact locale and orders warning
candidates using the final directory state. A zero ID identifies an
absent Strings argument. UINT_MAX leaves a missing table pending
until a diagnostic actually requires a lookup. cli_grant_publish consumes the schedule, selects the call text and grant
requirements, formats each warning, discards suppressed candidates
and appends a typed CliCompileError in a K arena. It returns eight words
per row. The first six are the shared diagnostic. The remaining two
describe the message bytes indexed by the diagnostic’s message ID. Only
a nonnegative count publishes the batch. Rust converts the selected IDs
to the public strings, path and span and returns the records.

The directory sweep takes the branch expressions from Rust sources(),
substitutes a single entry and stat response, then compares the K request
and the host's Path ordering on one million generated lists. It includes
Unix names that cannot be represented as UTF-8. Diagnostic rendering is
checked on the public warning text and the full CompileError values.

## File accumulation

The application reader uses `cli_grant_collect` to append each file's
literals to one store. A two-word cursor records the visible byte and row
word lengths. K owns both lengths, the copied bytes and rebased ranges.
On refusal neither length nor any prior entry changes. The host supplies
fresh file bytes and disjoint scratch loans, grows backing storage and
releases the store on completion or cancellation.

## Reproduction

Run `./check.sh` after sourcing the lane environment. Elsewhere provide
`RUST_TREE`, `CARGO_TARGET_DIR`, `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR` and both source pins as in PORTING.md. Use a Unix host
with the pinned Rust toolchain, Cargo registry, Python 3, Node, Clang and
kmutate. The check writes [evidence.json](evidence.json). The unfiltered
stock and adapter Cargo commands are both required for rung 3. A failure
leaves the script red and records the failing names and differences.

* `./check.sh --group` runs through the differential and mutation checks.
  The lead uses this mode to combine adapters before running Cargo.
* `./check.sh bench` prints paired lexer timings and a separate peak
  heap measurement. See [research.md](research.md) for the protocol.
* The default mutation runner uses the lead's scratch cache. Set
  `CLI_FRESH_MUTATIONS=1` for a new sweep. On a compiler refresh,
  `CLI_GRANTS_PRIOR` can point at a previous group evidence file.
  A retained audit must match the generated test, implementation,
  import closure, vectors, mutator, command and equivalence ledger.
  Each retained audit identifies its original compiler.

All fourteen production modules build with Lean. The check compares
original Rust transcripts with the committed vectors and requires every
named replay on optimized native, ASan/UBSan, Pilot and wasm32. Six
early returns test value mismatches. Another six probes return the
correct Rust values, with an independent check for a successful K call.
Ten further controls skip or alter path insertion, path sorting, literal
collection, statement traversal and diagnostic publication.

## Account builds

[account.json](oracle/account.json) records arguments, input documents,
prior contents, diagnostics, status and file effects from all seven cases.
The Rust observer copies each command at the process boundary, retaining
the original assertions. It normalizes the source root and output path.
Where the TypeScript driver is missing, the test returns early. A separate
probe still exercises the development flag with the same input. On a host
with the driver the original test validates both bundles.

Each main and watch source runs against the shared syntax K lexer. The
[reference tokens](oracle/account.tokens) include raw and cooked tokens,
coordinates, literals and errors. The application driver additionally
compares K secret names, grant checks and source lookups on the captured
fixtures. The executable comparison repeats the builds with both grant
sources replaced. Command parsing, Contract parsing after lexing, target
selection, lowering and plan publication still run in Rust. This group
claims test replay and ownership of the grant operations only.

## Size and limits

The fourteen group modules have 1,292 lines of K. These totals use physical
lines and exclude the shared CLI and dependency snapshots. The following
scaffolding is excluded from coverage.

| Location | Role | Lines |
|---|---|---:|
| `oracle/adapter/*.rs` | Host conversion, OS requests and binding imports | 534 |
| `oracle/adapter/install.py` | Scratch overlay | 17 |
| `oracle/*.rs` | Reference capture, comparisons, controls and benchmark | 1,989 |
| `oracle/*.py` | Joining, vector generation and runners | 744 |
| `oracle/*.in` | K test templates | 602 |
| `vendor/syntax/oracle/` | Unchanged Rust vector and K replay helpers | 347 |
| `check.sh` | Launcher | 12 |

The loan ABI uses u32 indices. Files, row stores and aggregate byte ranges
must fit that representation, including any sentinel slots. No test covers
larger inputs or host allocation failure. The filesystem adapter uses Unix
byte paths. The Wasm tests exercise the K computation with recorded inputs
and responses. They use no native directory handles.
