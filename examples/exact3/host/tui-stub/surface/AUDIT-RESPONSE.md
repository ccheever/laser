# Surface audit response

Both assigned rows remain partial at rung 2. The audit found no
wrong K result or accepted mutation in its twelve probes. The adapter
comparison reproduced the large-input panic described in F4.

## F1. Darwin archive symbols

[The link helper](oracle/link.py) reads defined text symbols with
`nm -g`, ignores one leading underscore when identifying the public
API and preserves its original spelling. It looks for llvm-objcopy
on Darwin and also accepts objcopy. LLVM 18 rejected
`--keep-global-symbol` on Mach-O here, so Darwin helpers get unique
names per archive. The helper verifies the full resulting symbol set.

The full check exercises both export policies with native archives.
Where the LLVM cross tools are available it also compiles an arm64
Mach-O object and checks the owner and formatter archives with
llvm-nm. Both probes ran on Linux. A native macOS run is still
unverified by this lane.

## F2. Mutation inputs

The initial digest check found only frames stale. The full check now
recomputes the inputs for all nine modules, including registry,
transport and messages. The digest includes the recorded compiler,
the actual focused concatenation or owner dependencies, test text
and relevant bounded challenges. A separate digest covers the
executable sweep stages. Changing the concatenated input or runner
invalidates a record. Historical harness hashes were reconstructed
from the unchanged focused runner and the original owner command.

The edited frames, args and messages modules each refused 40 of 40
sampled changes. The fast stage used just that module's three-arm
replay. A survivor would also run Wasm. Six unchanged samples retain
their compiler and counts. Across the nine modules, 354 of 360 edits
were refused, including seven bounded refusals. The six remaining
registry edits have individual [equivalence arguments](mutation-survivors.tsv).
One intermediate check stopped at `AssertionError: if tag==2:` because
the new reader introduced a second match for a targeted edit. The
original site is unique again and the args sweep was repeated.

## F3. Rust evidence

The review machine ran out of disk. The lane repeated the full
[check](check.sh) in a clean local clone with a fresh surface build
directory and no LANE_ROOT. Stock and adapted Cargo runs use the
same pinned workspace, original test sources and test names. The
check also re-harvests the committed vectors, compares generated
answers, runs the live VM harness and seeds targeted faults. The
[run record](evidence.json) contains commands, counts and outcomes.
The pinned compiler's Unicode Debug table is regenerated and checked
against the vendored provider. The four base files matched 007.

## F4. Wide transfers and lifetime

[The VM regression](oracle/live.rs) maps a read-only zero-filled
region and passes slices of 2^32 minus one, 2^32 and 2^32 plus one
bytes. The first nine bytes encode Number(0). Rust ignores the
remaining input. Before the fix the old scalar binding returned
`OverflowTrap` at 2^32 and the adapted harness panicked at
`wire.rs:82:89`. The current harness also tries the same lengths
as UTF-8 signature keys.

* [The K reader](args.lsrk) accepts a window at each field boundary.
  The Plan count limit guarantees that a field and its count check
  fit in that window. K tracks nesting, pending children and arity.
  Both readers are compared with the same million Rust results,
  including progress and errors. The bridge keeps wide offsets and
  sibling links. The formatter can render a mismatch in fragments.
* The K string header emits the low word of the full length, as in
  Plan's writer. Reply bytes drain through bounded owner calls. The
  adapter has no additional reply-capacity error. K tests cover
  lengths above u32 and the harness round-trips multi-page Unicode
  strings and nested records. It also checks duplicate signatures,
  shared prefixes and a parameter span crossing a page.
* K snapshots frame pages before reentrant option access. Host glue
  joins the final Arc and long diagnostic text. K selects the
  unsubscribe operation and handles negative, NaN and saturating
  indices. A private observer in the harvest binary compares
  retained rows and ID bytes after repeated cancellation, then
  separate disposal of two generations. As in stock Rust, cancellation
  deletes an array slot but registrations persist until disposal.
  There is no fixed bound on the number of retained registrations.
* [The controls](oracle/controls.py) check every generated binding
  before and after a K call. For every public entry they also call
  K and return the original Rust body, record that the body actually
  returned and require the entry's expected binding trace to differ.
  A second control poisons successful K returns within the selected
  entry and requires failure or an answer change.

Only the mapped inputs span 4 GiB of virtual address space.
Tests of multi-page replies, frames and retained IDs use smaller
allocations. No 4 GiB output or fully populated 4 GiB tree was
allocated. The host still supplies the wide page directory, VM,
terminal storage and synchronization described in [coverage](coverage.csv).

## Observed results

The clean run passed 49 tests per arm, 251 committed assertions,
15 million generated comparisons, both sets of 15 Cargo tests and
51 targeted faults. The original tests reached 34 bindings. The
new page directory avoids projecting, partitioning, selecting and
retaining an empty batch when no page exists. Those four calls
still ran in the live comparison. The harness observed all 43
bindings, refused each bypass and discarded result, and refused
the two controls for each of ten public entries. Four stock returns
gave identical output and were detected by the missing binding trace.

The retained table went from 33 rows and 66,096 ID bytes to 32 rows
and 96 bytes after retiring generation 42, then to zero after
retiring generation 43. All three mapped lengths decoded as 0.0.
