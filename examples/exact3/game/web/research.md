# Browser shell port findings

## Ownership and open boundaries

The fifteen local K files declare 112 web functions. Seven source and
example rows have complete implementations. K controls Canvas2D's game
decisions and replay, the panic receipt, reload and the schema generator.
The hook requests atomics, locking, downcasts and payload formatting.
Reload requests one guarded operation at a time and interprets completion
before advancing. K requests registration rows, child ordinals and closing
events from each borrowed shape. The registry uses one-based indices and
an ordered permutation. Shape equality is the game/data operation. K
writes the escaped Debug spelling of names, including Unicode escapes.
Rust retains the dependency handles and supplies output storage and I/O.

The four partial rows still need the host. The unmodified deferred tests
inspect a Vec<String> and inject a duplicate. Pending HostRecords, backing
allocations, reader handles, guarded game and GPU calls, hook installation,
atomics, mutexes and stable output pointers live in Rust. K owns the flat
held and omission maps and requests each bridge operation in order. It
decides when a failure discards a batch. For devices it selects the
physical control rows and pad buttons, consumes invalid stamps and orders
flush, parse, wheel check and rebind. In the session it consumes a refusing
item, retains the sorted suffix, and charges an advance only on
acknowledgement. The host drops the consumed handles. The stamp uses one
u64 with an absent marker distinct from every admitted bit pattern.

An open set of Rust callers supplies games, destructors and deferred
closures. A fixed callback table covers Canvas2D and the device tags but
cannot enumerate that caller set. The other boundary is downstream Rust
macro expansion. Three partial files declare those macros. The six-line
Wasm example is entirely a platform entry and stays intact. The lane
BLOCKERS.md lists affected spans and reproductions. Credit on a partial
row applies only to the K operations in coverage.csv.

## Sources and helper inventory

* Base 006 supplies UTF-8 scalar decoding, validation, whitespace,
  comparison, radix and decimal digits, shortest float rendering and
  SHA-256. The local Debug exponent rule resides in oracle/format.lsrk.
  It serves the separate compiler-format fixture only.
* game/data supplies the GDReader type, canonical blob decoding,
  copy, validation, hex output and the Debug escape run table. game/host supplies
  gh_place. game/core supplies the development topic prefix. GPU device
  supplies its command tags. Copy the files unchanged, then select
  complete declarations in oracle/join.py. The GPU and data ports both
  use gd_ prefixes. The join avoids unrelated wire declarations.
* The session clock snapshot, scenario proof helpers, GPU wire routines
  and shared type files are vendored for their boundaries. They do not
  provide the typed Rust Session, Frame or proof macro. The web build
  uses the live session's clock loan and its own conversion to time and
  queue offsets. It cannot replace a live clock with a second instance.
  The compiled example uses the standard game path. The optional
  exact_architecture proof expansion is untested.
* Local K helpers replace the Rust integer and byte writers, simple JSON
  quoting, line and binding scanners, status and request tags, stable
  slot permutation, held map, scoped ids, sorted byte-key index and
  token writers. No external Rust dependency was added. No simulated
  world, renderer or callback returns a canned result.
* There is no shared web record. Native record imports cannot represent
  a Vec, callback or reader and the Wasm tests need the same declarations.
  The generated float unit removes import lines and normalizes leading
  two-space indentation in the temporary digest join. Vendor bytes stay
  intact. For the u64 shift in gw_word the compiler accepted a named
  u32 shift count where the inline product produced LSR0105.

## Compiler sweep

The joined runtime has no dynamic eq_at needles, duplicate declarations,
signed i64 slices, arena requests or single-precision expressions. The
pinned compiler also checks unresolved calls. The largest fixed local
array totals per function were 20 bytes in the runtime, 1,326 in the web
suite and 1,920 in the float unit. The scan counts explicit FixedArray
storage. It does not measure total native or Wasm stack usage.

The runtime uses no platform math functions. The base snapshot supplies
Unicode 18 property tables. The check regenerates the expected Debug
spelling, whitespace and control properties from the pinned Rust standard
library for all 1,112,064 scalars and compares them with the compiled K
functions. The stamp generator compares missing results by NaN class
and all other results by bits. Its NaN input has specified bits.

## Evidence and limits

The stock harness writes 54 stamp observations and 865 trace records
using the original public crate and copies of fixture helpers. Raw order,
retained credit, retry, refusal and poison state, turn bytes, hashes,
and message and output lengths or digests remain in the trace. The
adapter run matches the whole trace and both Canvas2D outputs exactly.
The Rust game tests exercise the original callbacks. The K-only replay
extracts 350 distinct assertions, including the canonical 18-row wire
fixture. It uses recorded field values for some writer checks. That
is weaker than replaying a complete game in K. The integrated comparison
covers the surrounding calls. 62 additional tests cover private state,
bad loans, equalities and release decisions. All 412 pass optimized,
ASan/UBSan, Pilot and freestanding Wasm. Lean approved 431 sites and
retained 157 checks across 145 functions on each target.

A second probe checks 27 observations in both workspaces. It exercises
the 65,506-byte publication limit and its precedence against BOM and
control rejections, print panic text, the warmup and clock paths, held
action bytes, binding changes, pad bounds, device flags, public lengths, publication
readers and omission decoding including UTF-8 before trailing data.
The two stock and linked traces agree on every observation.

The deterministic generator compares one million cases per entry for
ten paths. It uses verbatim private functions or snippets from the Rust
tree alongside public devices::rows and data::decode. Cases compose
lines, Unicode whitespace, parser errors in competing rows, arbitrary
tag bytes, short headers, overflow lengths, signed zeros, nonfinite
values and multi-chunk receipt cuts. It checks full binding refusals,
word spans, schema errors, omission offsets, action rows, adoption
slices, JSON and clock bits. A failure reports the first input and
generator state. These bulk checks use the native ABI.

The native binding log begins after the constant generator exits.
It observed 100 of 108 exported web bindings directly at run time.
K calls gw_claim, gw_receipt, gw_name, gw_prefix, gw_admit and gw_scope internally.
Release Wasm calls gw_message_slot on diagnostic reads. The poisoned
release path through gw_message_code has direct K tests only. The
integrated native guard test exercises a different diagnostic path.
For each of the 100 directly observed bindings, the runner re-executed
a successful caller with an early error at that entry. All 100 skips
were detected. No runtime behavior is credited for generating constants.

Both Cargo workspaces passed the same 52 tests. They comprise 40 web
tests including the Canvas2D example, two bridge tests and ten fixture
tests. The native float and canonical publication fixture tests in the
original tree do not call web. They have separate K comparisons and
stay at rung 2. All 214,336 float pairs were compared in the optimized
native build, including the seeded tails and powers of two. The 86
named cases and one short loan run on all three builds. SHA-256 also
matches the abc test. The browser check compares 16 calls into two
release Canvas2D modules in Node including bad make, bad input, a
stamped press and release, clock flush, snapshot, save and load.
No browser DOM, GPU hardware or JavaScript test suite was exercised.

The fast negative suite clones individual functions and redirects a
specific regression to each mutant. All 164 named web faults failed their
tests. One Debug exponent mutation failed separately. The independent
audit applies kmutate to copies of each implementation file. It selects
tests by transitive calls and uses 16 representative cases for the
fixture-only formatter. Each changed file is built in isolation.
Of 620 faults, 609 were refused and 11 were equivalent under the recorded
contracts. See mutation-audit.tsv and mutation-survivors.tsv. The reviewer's
extra loop-counter mutation is recorded separately from these 620
trials. The review sample replay rejected all eleven changes that could affect
results. The seeded sample cannot establish that every possible change is caught.

## Misses and corrections

* The independent review found a sign loss at negative zero during
  truncation, an untested move from x=1 to x=0, an untested invalid
  UTF-8 refusal and a receipt contract open to unknown modes.
  [The response](AUDIT-RESPONSE.md) records the inputs and results.
  The original suite with those four tests added passed 407 of 409.
  Truncation now converts positive finite values only and a receipt
  checks its operation before reading the prefix.

* A new independent bridge mutant removed the held-credit guard.
  The two added packet cases cover previous credit of 2 against total
  credit of 1 and 2. At equality the new payload replaces the old one.
  Below it the packet planner must return the failure sentinel before
  subtracting credit. The fast suite also disables this exact guard.
* The earlier pre-audit sample initially accepted six non-equivalent faults. Two
  changed overflow detection in gw_extent. Two changed the optional
  child or uncapped string rule. Two changed the empty-key header or
  the disabled publication reader flag. Added tests for those cases,
  including all 16 reader and queue flag combinations. The repeated
  sweeps refused all 120 faults across those three files.
* Width checks now cover additions before allocation, packet and
  aggregate refusal counts, frame storage, device counts, schema
  indices and queue capacity. The adapter reports refused input loans
  through the session or schema error path. Panic writers lend at most
  a representable prefix. K chooses truncation or typed overflow long
  before that bound. The tests use scalar counts for 32-bit extremes.
* A fresh archive ran the full check on Linux x86-64. File digests and
  modification times under game/web were unchanged. The K-only build
  repeated with RUST_TREE, EXACT3_BASE and EXACT3_PIN unset. The same
  scripts use environment tools on both platforms. macOS arm64 remains
  unverified here.

* The first pass of the new compiler audit found no silent hazard in
  the web sources. The build scans the joined web, test and formatting
  units. During development two helpers collided with Canvas2D names.
  The check now rejects duplicate declarations before compilation.
  A counted validation loop ran on all three builds but failed Lean's
  cutpoint check. An explicit cursor verified with the same bounds.
* An EOF mutation stalled the action parser. Its outer loop is now
  bounded by the input length. A reload adapter compile error needed
  a Vec annotation on the decoded action loan. The diagnostic string
  has static lifetime through a host cell initialized from K at runtime.
* The expanded audit caught missing checks for an absent map withdrawal,
  unequal name lengths, exact refusal size and unsatisfied capacity,
  plus printable spaces, array length radix and explicit sequence caps.
  A shorter probe key also detects the unsafe comparison a mutant makes
  when lengths differ. All 40 faults in each of bridge.lsrk and
  schema.lsrk now fail.

* An early adapter setup appended the original packet tests twice
  (E0428). The harness now appends the original test suffix exactly once.
  Including page.rs at a fixture crate root produced E0433 for a super
  path. Crate visibility works in both layouts.
* Initial browser linking selected a cached native archive and left
  laser_gw_receipt undefined. The adapter now has a distinct build
  script, explicit native and Wasm search directories and rerun inputs.
  The release Wasm object uses the emitted K C with contraction disabled.
* A live Walk with an attached view has no camera. That probe returned
  E0004 and subsequent E0001. The trace retains that result and uses a
  fresh game for adoption. A later input probe needed Tick(0) in place
  of an integer literal (E0308).
* Early faults escaped around equal bounds, expiry, unusual NaNs,
  invalid UTF-8, unsigned conversion and storage guards. A malformed
  decoder mutant stalled before the binding loop was bounded by byte
  length. A short turn buffer still returned failure after an unintended
  write. The new test observes the prefix as well as status.
* The packed data structures trade allocation for extra copying. The
  held map searches linearly and uses eight header bytes per name.
  Sorting creates host vectors for timestamps, indices and slots. A
  packet currently obtains a full 65,536-byte loan even for a short
  transfer. Large inputs near u32 index limits and allocator failure
  in adapter temporaries have no end-to-end evidence. The action
  scanner's web loan includes src.len + 3 u32 slots.

## Baseline

[Raw samples](oracle/bench.txt) from the pre-audit compiler run cover
500,000 stamp and consume pairs
per measurement. Both optimized paths use the same eight timestamps,
one warmup, alternating order and a checked rolling sum. The median of
nine samples was 1,035,239 ns for Rust and 2,771,597 ns for K including
two generated binding calls per pair. The retained field sizes were
16 and 8 bytes respectively with no per-call allocation. This measures
stamp storage alone. Process memory, full session latency and queue
allocation costs remain unmeasured. The shared machine's timing spread
is large.
