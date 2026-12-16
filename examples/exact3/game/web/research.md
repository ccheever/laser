# Browser shell port findings

## Ownership and open boundaries

The 22 local K files declare 132 web functions and ten shared records. Seven source and
example rows have complete implementations. K controls Canvas2D's game
decisions and replay, the panic receipt, reload and the schema generator.
The hook requests atomics, locking, downcasts and payload formatting.
Reload requests one guarded operation at a time and interprets completion
before advancing. K requests registration rows, child ordinals and closing
events from each borrowed shape. The registry uses one-based indices and
an ordered permutation. Shape equality is the game/data operation. K
writes the escaped Debug spelling of names, including Unicode escapes.
Rust retains the dependency handles and supplies output storage and I/O.

Four source rows remain partial. The production library imports
the ten Web records in rows.lsrk. The adapter lends storage typed by the generated
bindings. K builds the queue entries, orders stamps, drives delivery and
moves the remaining rows after refusal. It charges an advance only on
acknowledgement. The host transfers corresponding byte loans, caller data and function
pointers by the returned indices. The stamp uses one u64 with an
absent marker distinct from every admitted bit pattern.

K decodes InputEvent and Physical, checks LookPart transport and selects
control requests. Device operations use numeric tags in place of captured
closures. For a valid look the adapter calls core's decoder again to obtain
the private value accepted by the installer. GPU command fields become
a flat numeric loan. K selects staged commands, writes frame bytes and
returns arena, stage and length metadata. One WebOutput selects pointers,
lengths and visibility. The release host stores the five-byte poison code
K writes when the session is created.

The bridge stores pending WebHost offsets into a byte pool. One gw_drain
updates the packet, refusal rows, retry positions, credit and held map.
K also encodes the holding sample. A direct K request selects message
delivery without storing a host function pointer. Rust lends publication readers and the
deferred Vec<String> inspected and modified by the original private tests.
Debug builds expose VecDeque conversion for those probes. HostRecord and
Physical still expose the public Rust Data declarations. Their derived
codecs do not implement production packet output or Physical admission.

An open set of Rust callers supplies games, destructors and deferred
closures. A fixed callback table covers Canvas2D and the device tags but
cannot enumerate that caller set. The other boundary is downstream Rust
macro expansion. Three partial files declare those macros. The six-line
Wasm example is entirely a platform entry and stays intact. The lane
BLOCKERS.md lists affected spans and reproductions. Credit on a partial
row applies only to the K operations in coverage.csv.

## Sources and helper inventory

* Base 007 supplies UTF-8 scalar decoding, validation, whitespace,
  comparison, radix and decimal digits, shortest float rendering and
  SHA-256. The local Debug exponent rule resides in oracle/format.lsrk.
  It serves the separate compiler-format fixture only.
* game/data supplies GDReader, canonical blob decoding, copy, validation,
  hex output and the Debug escape run table. game/host supplies gh_place.
  game/core supplies the development prefix, event wire walker and look
  decoder. GPU device supplies its tags and wire encoder. All 24 vendored
  files are unchanged copies. oracle/join.py selects declarations and
  renames the GPU copy of the private gd_utf8 helper in the temporary
  build to avoid a collision with game/data.
* The adapter generator reads GPU type and variant declarations to
  project Rust fields into the dependency's word layout. No Rust Wire
  methods are copied. The K library builds without these projections.
  The session clock snapshot, scenario proof helpers and type files
  document the remaining boundaries. The live clock comes from session.
  The optional exact_architecture proof expansion is untested.
* The freestanding build uses the driver copied from layout/api to
  lower overlapping row copies to Wasm memory.copy. The browser archive
  also compiles the emitted C with -mbulk-memory.

* Local K helpers replace the Rust integer and byte writers, simple JSON
  quoting, line and binding scanners, status and request tags, stable
  slot permutation, held map, scoped ids, sorted byte-key index and
  token writers. No external Rust dependency was added. No simulated
  world, renderer or callback returns a canned result.
* Seven K sources import the shared records. For the production build
  oracle/join.py combines their import lists and checks agreement with
  the declared types. Test and fault generation inline the same text.
  The float unit normalizes leading indentation in the temporary digest
  join. For the u64 shift in gw_word the compiler accepted a named u32
  shift count where the inline product produced LSR0105.

## Compiler sweep

The joined runtime has no dynamic eq_at needles, duplicate declarations,
signed i64 slices, arena requests or single-precision expressions. The
pinned compiler also checks unresolved calls. The largest fixed local
array totals per function were 768 bytes in the runtime, 1,326 in the web
suite and 1,920 in the float unit. The scan counts explicit FixedArray
storage, including nested numeric records with field padding. It does
not measure total native or Wasm stack usage.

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
covers the surrounding calls. 88 additional tests cover private state,
bad loans, equalities and release decisions. All 438 pass optimized,
ASan/UBSan, Pilot and freestanding Wasm. Lean approved 740 sites and
retained 374 checks across 192 functions on each target.

A second probe checks 43 observations in both workspaces. It exercises
the 65,506-byte publication limit and its precedence against BOM and
control rejections, print panic text, the warmup and clock paths, held
action bytes, binding changes, pad bounds, device flags, public lengths, publication
readers and omission decoding including UTF-8 before trailing data.
The two stock and linked traces agree on every observation.

The deterministic generator compares one million cases per entry for
23 paths. It uses verbatim private functions or snippets from the Rust
tree alongside public devices::rows and data::decode. Cases compose
lines, Unicode whitespace, parser errors in competing rows, arbitrary
tag bytes, short headers, overflow lengths, signed zeros, nonfinite
values and multi-chunk receipt cuts. It checks full binding refusals,
word spans, schema errors, omission offsets, action rows, adoption
slices, JSON and clock bits. Added event and look transport, frame
encoding, Physical admission, holding bytes, queue placement and axis
validation. Clock and placement inputs and axis values include both
zeros, both infinities, NaNs and subnormals. Decoded axes compare by
bits before any canonical re-encoding. Six invalid ABI loans must fail.
A generator mismatch reports the first input and seed. These bulk checks use the native ABI.

The native binding log begins after the constant generator exits.
It expects 106 of the 128 exported web bindings to be called directly.
K invokes 20 internally. Release Wasm calls gw_message_slot and
gw_message_code during session setup and gw_message_slot on diagnostic
reads. The poisoned branch has direct K tests. The browser run does
not provoke an actual release panic. The native guard test exercises a
different diagnostic path.

Each of the 106 observed bindings is exercised with both a skipped
call and a change to the result after K succeeds. All 212 controls
were detected. The gw_actions probe compares the effect of changing
the player in an output triple to a separate stock run. It rejects a
Rust parser substituted after the call. Other controls can detect an
effect through a failed test or a changed example. These controls do
not establish full branch coverage.

Both Cargo workspaces passed the same 52 tests. They comprise 40 web
tests including the Canvas2D example, two bridge tests and ten fixture
tests. The native float and canonical publication fixture tests in the
original tree do not call web. They have separate K comparisons and
stay at rung 2. All 214,336 float pairs were compared in the optimized
native build, including the seeded tails and powers of two. The 86
named cases and one short loan run on all three builds. SHA-256 also
matches the abc test. The browser check compares 17 calls into two
release Canvas2D modules in Node including bad make, bad input, a
stamped press and release, clock flush, holding, snapshot, save and load.
It compares arena length and stage metadata on every call.
No browser DOM, GPU hardware or JavaScript test suite was exercised.

The fast negative suite clones individual functions and redirects a
specific regression to each mutant. All 202 named web faults failed their
tests. One Debug exponent mutation failed separately. The independent
audit applies kmutate to copies of each implementation file. It selects
tests by transitive calls and uses 16 representative cases for the
fixture-only formatter. Each changed file is built in isolation.
All 22 executable files were swept on 3214567e. The [ledger](mutation-audit.tsv)
binds the runs to their compiler and source inputs, including the
selected tests and dependencies. Checked native assertions ran first.
The remaining trials used laser test. There were 845 refusals and
[15 equivalent changes](mutation-survivors.tsv) in 860 trials.
The previous reviewer's loop change is separate. Neither sample is
exhaustive.

## Wide fields

The audit identified five early refusals in the old adapter's size
checks. A scalar probe reproduced each. gw_header takes a u64 length
and small header and seed loans. The session still owns the remainder.
For long action lists gw_lines carries the absolute byte offset, player,
parse state, previous CR and action start. It leaves up to four bytes
for the next loan to avoid cutting a scalar. The host retains candidate
rows until every chunk passes. Short lists use the original triples.

Schema and reload output use bounded templates and text chunks. A
marker is interpreted only in the template. User bytes never become
part of the control stream. K selects the punctuation, quotes, escapes
and ranges. The registry stores a sorted permutation of handles.
gw_seek updates the binary search bounds and moves the handles.
The host supplies the requested keys in chunks. Large name tables
use that same search and gw_segment carries the validity state for
each name. The small contiguous table path remains covered.

Six generated comparisons cover wide headers, action chunks, segmented
validation, Debug labels, JSON quoting and holding lines. The linked
examples exercise a split emoji, marker characters and a multi-loan
player number. The K tests cover maximum u32 argument size and a CRLF
split with offsets above 2^32. Actual multi-gigabyte allocations, over
2^32 schema nodes and allocator exhaustion were not tested.

## Misses and corrections

* A05 dropped the incoming shape check. A06 treated idle input as
  movement. Both were accepted by the earlier suite. The new nested
  registration and idle Walk observations reject both. The new
  [audit response](AUDIT-RESPONSE.md) describes the two regressions
  and the successful-answer controls.
* During the new run the clock perturbation went unnoticed because
  advance also flushed queued input. The probe now reads held actions
  immediately after clock. New short-loan tests detect a missing second
  escape-byte check, an action scanner EOF read and a two-slot triple.

* The updated archive initially failed to compile because gw_public
  expects WebFrame by value. Passing the generated Copy value corrected
  E0308. The freestanding suite had also failed to link memmove before
  enabling bulk memory. A handwritten axis vector reused a byte from
  another case. Resetting that byte made its intended input explicit.
* Initial fault runs missed empty and unequal row loans, the second
  surviving queue position, the contact error tag, short frame headers,
  staged command traversal, short physical batches, invalid packet ranges
  and credit failures. Added six direct ABI checks and private cases for
  these results and edits. The four surviving sample mutations preserve
  behavior at equal bounds or on an already latched read error.

* The independent review found a sign loss at negative zero during
  truncation, an untested move from x=1 to x=0, an untested invalid
  UTF-8 refusal and a receipt contract open to unknown modes.
  The response at aa4e82d684 records the earlier inputs and results.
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
* A fresh archive ran the full check on Linux x86-64. File digests under
  game/web were unchanged. The K-only build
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
  Sorting uses temporary loans for timestamps and indices.
  Compaction requires storage for both queues and associated handles. A
  packet currently obtains a full 65,536-byte loan even for a short
  transfer. Large inputs near u32 index limits and allocator failure
  in adapter temporaries have no end-to-end evidence. Short action
  loans use src.len + 3 u32 slots. Long lists use a bounded u64 loan.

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
