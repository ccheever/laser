# Browser shell port findings

## Ownership and open boundaries

The 11 partial rows describe 60 web functions. K publishes bytes, returns
refusals, owns the sorted name index and the flat held and omission maps,
chooses publication and retry steps, and drives the timestamp queue.
The queue consumes a refusing item, keeps the sorted suffix, and charges
an advance only on acknowledgement. The host drops the consumed handles.
The stamp occupies one u64. Its absent marker cannot alias any admitted
stamp, including negative zero.

The shell still needs public Vec and String fields, boxed deferred
callbacks with captured Rust values, and the original Game and Data
interfaces. The unmodified deferred tests themselves inspect a
Vec<String> and inject a duplicate. Pending HostRecords, backing
allocations, reader handles, guarded game and GPU calls, hook installation,
atomics, mutexes, and stable output pointers remain in Rust. Reflection
walks and compares Shape in Rust. K receives events and Debug labels,
decides which declarations collide, writes diagnostics, and formats the
shape and export text. Rust joins the results and prints them. Wasm
exports are Rust consumer macros. The six-line Wasm example stays intact.

The adapter is substantial. Rung 3 on a partial row applies only to
the runtime K operations named in coverage.csv. The web crate does
not yet meet the ownership bar for a complete crate. The compiler
probes in the lane BLOCKERS.md cover callback types, public owning
fields, generic traits, host imports, synchronization and macros.

## Sources and helper inventory

* Base 004 supplies UTF-8 scalar decoding, validation, whitespace,
  comparison, radix and decimal digits, shortest float rendering and
  SHA-256. The local Debug exponent rule resides in oracle/format.lsrk.
  It serves the separate compiler-format fixture only.
* game/data supplies copy, validation and hex output. game/host supplies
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
covers the surrounding calls. 31 additional tests cover private state,
bad loans, equalities and release decisions. All 381 pass optimized,
ASan/UBSan, Pilot and freestanding Wasm. Lean approved 334 sites and
retained 107 checks across 82 functions on each target.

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
specific regression to each mutant. All 96 named web faults failed their
tests. One Debug exponent mutation failed separately. The independent
audit applies kmutate to copies of each implementation file. It selects
tests by transitive calls and uses 16 representative cases for the
fixture-only formatter. Each changed file is built in isolation.
Of 460 faults, 444 were refused and 16 were equivalent under the recorded
contracts. See mutation-audit.tsv and mutation-survivors.tsv. The seeded sample
cannot establish that every possible change is caught.

## Misses and corrections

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

[Raw samples](oracle/bench.txt) cover 500,000 stamp and consume pairs
per measurement. Both optimized paths use the same eight timestamps,
one warmup, alternating order and a checked rolling sum. The median of
nine samples was 978,552 ns for Rust and 5,511,031 ns for K including
two generated binding calls per pair. The retained field sizes were
16 and 8 bytes respectively with no per-call allocation. This measures
stamp storage alone. Process memory, full session latency and queue
allocation costs remain unmeasured. The shared machine's timing spread
is large.
