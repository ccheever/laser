# Session sources study

## State and ownership

The previous adapter had five independent Rust fields for a source
snapshot. The shared SesSources record now points into a metadata loan
and one ranked graph. The name index and path index must advance at
the same rank. Replacing a name leaves the design rank unchanged.
Inserting before a selected file increments its rank. The publication
step computes both graph digests before it copies either into the loan.

Three hashes have different meanings. The file and graph revisions
use the host algorithm. The public Contract label is a SHA-256 digest
over framed files. A K arena builds the Contract input in app-first
order so the first invalid UTF-8 diagnostic follows Rust's traversal.
The Contract provider supplies the canonical order for hashing. The
group vendors the host revision functions from session/host and the
digest and revision files from contract/cli/locations. Base 007 supplies
JSON events, string unquoting, number formatting, UTF-8 and digest
primitives. Scratch assembly joins the private helpers. The test-only
style dependency comes from engine/style, including its transitive K
files and its Rust adapter. All vendor comparisons use file contents.

The shift record stores the file range, both revisions and the signed
delta. Graph labels have one or two local slots. Apply and revert share
the same movement routine. On a stale caller it leaves the preceding
published movements intact. The optional held slot refers to the same
host identity through both directions.

Provenance uses the shared reader and location records. K selects the
request kind, binds serial and snapshot, rejects missing columns before
a host query, checks the entire enclosing path chain, and writes public
positions. Zero is a valid supplied column. An empty list has a live
result slot. A stale completion cannot retire a pending request.

## What still runs in Rust

* Contract discovers files, selects a design, compiles overlays and
  supplies diagnostics. The shim canonicalizes paths, traverses
  ancestors, performs file I/O, converts path components, assembles
  the typed BTreeMap return value and formats compiler errors. In particular public_error
  and design_path still call the original providers.
* Contract Syntax parses the text and supplies expression, element,
  attribute and use spans. Rust still walks the tree, extracts literal
  attributes and assembles typed identities and caller chains. The
  adapter loans graph storage and grows it. It still owns the optional
  typed Identity and test ID while K owns their association.
* Engine execution, detail cloning and projections of live objects still
  belong to Rust. The reader binds a one-entry namespace for the duration
  of each synchronous borrow. The constant local slot does not identify
  a generation across separate engine calls. The missing provider APIs
  are specified in [NOTES.md](NOTES.md).
* All indices refer to single u32-sized loans. The adapter caps byte
  buffer growth at the binding limit. Aggregates that require paging,
  allocation refusal after partial insertion and non-Unix path encodings
  remain unproved. The comparison does not establish parity on these
  inputs. The two source rows remain partial.

## Checks and missed cases

The frozen 256 observations include the pinned clipboard graph, range
boundaries, edits, stale callers, graph updates, diagnostics, manifests,
public revision labels and development locations. K-only tests add
loan failures and invalid or repeated reader transitions. The initial 270
tests ran on optimized native, sanitized native, Pilot and wasm32.
The latest isolated join of sources with shared code passed 323 on
the same targets. It also checked 49 descriptor round trips and Rust
ABI projections. See [joined.json](oracle/sources-joined.json) and
[suite.json](oracle/sources-suite.json). This subset cannot establish
that all other groups build together. A second join in TSV order
with archive, sources and history passed 741 on each target, including
the 48 shared cases. See [the build](oracle/history-joined.json)
and [the replay](oracle/history-suite.json). Both joins used the
lead's combined.joined and suite.replay in a separate scratch copy.

The release comparison ran one million seeded iterations, with
499,968 invalid UTF-8 samples, 484,911 manifests with a string name,
and 521,721 stale shifts. The manifest generator combines duplicate
and escaped keys, nested arrays through the serde depth boundary,
Unicode, control characters, exponent limits, malformed values and
byte insertion. Each iteration also compares path aliases, publication
labels, byte slices, positions, caller paths, graph shifts and reader
behavior. The separate ranked path test compared 10,000 operations.
Generated query transitions exercise the protocol. Live engine
comparisons use a smaller compiled fixture. These runs cannot establish
R11 for the missing compiler and engine providers.

The initial omission probe missed ses_sources_redirect. The new
fixture selects z.forma from a manifest, inserts names on both sides
and edits the selected file via app.forma. The check now enumerates
all 34 original bindings called by the source adapters and rejects both early
default returns and changed answers after successful calls. Each
child must reach the requested fault and fail the comparison. These
controls do not cover the borrowed engine/style adapter.

The original checked range conversion lost Rust's release behavior
at zero and maximum coordinates. The new K range returns wrapped
offsets and a first-fault tag. A separate probe takes the two Rust
range methods and the original offset function from source and uses
the generated K binding. With overflow checks enabled and debug
assertions disabled it matched 527 panics among 1,029 cases, including
the panic text. With both settings reversed all 1,029 returned values.

The [first sweep](oracle/sweep-initial.tsv) exposed a missing empty
file name and two gaps in observation of the contract-only digest.
The [baseline sample](oracle/sweep.tsv) uses five kmutate faults in each
of the five edited implementations. It refused 24 of 25. The single
survivor changes column presence outside method 5, where the provider
ignores that flag. See [the equivalence notes](mutation-survivors.tsv).
The separate hand-seeded suite records the failing replay for each
change. The sweep input hashes include the shared modules, vendor
closure used in the replay, compiler, generator and observations.

## Build friction

The lead's Wasm replay uses a 1 MiB stack. On this compiler a cross-file
arena loan makes the linker option fail with
`Wasm arena loans between modules exclude custom shims and linker arguments`.
The normal library imports shift_capture directly. The joined replay
resolves the same provider in the root in scratch.

Linking both libraries first failed with `duplicate symbol: laser_crypto_digest`
and the three base SHA symbols. Removing the ABI annotation alone left
public symbols. The style selection fixture then linked both
libraries' number and text functions, including laser_base_compare and
laser_base_digits. The style assembly now keeps the shared base modules
private. Only its narrow provider needs to expose base_extent. The
pre-edit archives exported 96 and 67 Laser symbols with no overlap. A cached
Cargo build script also selected an older archive after the scratch ABI
directory changed. The package now links a local copy named by its
content digest. This preserves the vendored sources.

## Timing and memory

[The baseline](bench.json) has eleven ordered samples of 100,000
Shift::range calls on the same 32 UTF-8 lines. Median elapsed time
was 25,147,916 ns in Rust, 66,857,627 ns for the native K binding,
and 25,259,674 ns in the second Rust run. The median paired slowdown
was 172.5 percent. K validates UTF-8 on each call and Rust receives
a validated str. The benchmark includes the binding cost. Separate
whole-process peak resident sizes were 2,359,296 bytes in Rust and
1,572,864 bytes in K.
This is a shared-host baseline with high load. It cannot isolate
per-call allocation or establish end-to-end session performance.

## Package comparison

The final default check ran the stock and linked packages unfiltered
and serially with their own prebuilt CLI, offline and locked. Both
exact-session runs produced 432 passes, 11 failures, 73 ignored and
exit 101. The sets of failing names match. Both host-engine runs
passed 14 of 14. The package comparison is green, but rung 3 remains
false. See [the complete evidence](evidence.json) for both failure
outputs, including the nested named-host failure counted separately
from its parent.

The linked pinned source and five style origin tests also passed as
a separate fixture run. All five style cases called the native K style
library successfully. The observer records the distinct entry names
on each libtest thread. This supports replay at rung 1. The Linux
build excludes the three ignored macOS retired-instruction benchmarks
in style_cost.rs. Their inputs and instruction readings remain untested.

## Update 7 follow-up for authored.rs

The pre-edit run at 53bf1287eb regenerated the full comparison and
the 59 manual witnesses under 3214567e. The catalog adds three
K tests. Its 273 cases passed on all four targets. Lean approved 305
sites per target and left 226 checked. All 35 source adapter calls
were sensitive to omission and changed return values.

The old Rust insertion loop separately derived the public name rank,
detected replacement, copied the old path and inserted a second time.
The new store uses ses_index_store and ses_sources_accept in one call.
It checks both row capacities, compares an existing path and checks
path storage before changing the graph. The original source writer
checks content capacity. Each shortage identifies which buffer to grow.
An edit also publishes both digests and the adjusted design rank.

K now builds the local import table in SesSrcImport rows. Insertion
compares Unix path components rather than raw lexicographic bytes.
The Rust collection uses the last matching key's spelling and value.
One million iterations compared local imports, including the actual
OsStr keys, redundant separators, dot components, parents, absolute
paths outside the root and hidden file names. Rust retains the typed
return conversion, filesystem access and compiler-owned objects.
The selected design and unreadable file messages now come from K.

The first new mutation sample missed a disabled insertion shift.
Its fixture had the same name order and path order. Reversing those
orders exposed the missing movement. The rerun rejected all eight
faults in the fast stage. The recorded base sweep is still verified
against the original ordered list and renderer, now called base.order
and frozen.py, as well as the compiler and dependencies. Separate
hashes cover the catalog and its tests.

## Update 7 follow-up for provenance.rs

The old shim gathered a Vec of borrowed engine pairs, concatenated
file paths and recorded the ends in a second Vec. The new interface
consumes one borrowed path and two coordinates at a time. K stores
a nested typed row, advances both cursors, and discards the entire
prefix on a later invalid path. A short loan is retryable. Neither
empty names nor reversed or maximum coordinates are normalized.
The output Vec of host Place values is materialized from K's live
prefix. No Rust iterator callback survives the request.

ses_sources_begin combines initialization, optional column admission
and query dispatch. Nil and column zero remain distinct. The twelve
trait calls still require live CoreEngine objects. Only a synchronous
host namespace is supported. A private named K operation cannot
invoke an incoming host function on a borrowed engine.

The fast sweep rejected all eight sampled changes in chain.lsrk. It
verified the unchanged catalog result before running. The check
pins the binding list separately so deleting a call cannot remove
its negative test. Each binding is omitted and then given a changed
answer in isolated processes. Two further negative controls execute
the K call but return the Rust result for local imports or enclosing
callers. Both must fail the changed-answer challenge. These controls
are generated only in the comparison executable.

One million seeded iterations also checked streamed caller ranges and
the single-call query against the two-step protocol. Their input cases
include split UTF-8 characters, empty paths, reversed coordinates and
u32::MAX. The final library verified with 312 approved and 229 residual
sites on both targets. All 275 cases passed on the three Laser arms
and Wasm. The generated list now has 33 direct bindings, down from 35
after grouping the reader calls. Each omission and each altered answer
was refused. Only the two new collection projections additionally have
explicit stock-result substitutions.

## Host measurement

The remaining 180-line style_cost.rs file requires the macOS retired
instruction field from proc_pid_rusage. The three ignored cases use
separate samples around a live engine observation or turn. The sample
consumer in [instructions.lsrk](repro/instructions.lsrk) passes laser
check, including the guard on the second reading. Linux cannot supply
the two original samples. No elapsed-time substitute was counted.
