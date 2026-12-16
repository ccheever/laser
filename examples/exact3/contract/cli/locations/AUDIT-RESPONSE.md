# Locations audit response

The audited file is `contract/cli/src/component_costs.rs`. Keep shipping
Rust. The code cost query is at rung 2. The other four implementation
rows remain partial with producer dependencies listed in coverage.csv
and NOTES.md. No test row has been promoted.

## Wrong answers and missing tests

* **F1, E03 and E04.** Before editing K, I ran the two-instance
  Hello/X examples against fc34b4a902. Both failed. The old encoding
  rejected parent 5 and treated a present maximum u32 as absent.
  [The pre-fix report](oracle/pre-fix.json) also records the offset
  mutation. K now takes a separate presence bit, ignores parent values
  in the code query and follows only reachable parents in the node
  query. [The fixed cases](oracle/costs.lsrk) require both rows,
  Hello with one instance and eight bytes, X with one and zero.
  [The Rust differential](oracle/cost_cases.rs) checks absent, zero,
  out-of-range and maximum parents through the actual adapter.
* **G1, m3.** Three uses of (1,2), (1,3), (1,2) in a nine-byte
  pool mean seven expanded bytes and four residual bytes. Using the
  offset alone failed this vector on the old code. On the new code
  the control changes both the key and its hash. It also fails a
  collision case. The same pair twice is charged twice to the owner
  and subtracted once from the pool.
* **G2.** [The generator](oracle/generated.rs) retains the million
  public Hello comparisons. A second million exercises every code
  column, truncated owner lists, equal and empty names, Unicode,
  duplicate and overlapping spans, zero and maximum lengths, ties,
  parent presence and missing owners. Both sides share the shipping
  Plan and Declared types. The isolated oracle compiles the untouched
  code method and extracts the original node method verbatim into a
  harness with just the Sites columns they read. The corpus exercises
  the full map. The second comparison also exercises one million node
  maps with acyclic parents. The code method never traverses a parent.
* **Failure parity.** [Isolated processes](oracle/cost_limits.py)
  check missing instances, invalid node owner and a region count
  mismatch (E02, E11, E16). Both sides panic on each. E16 checks the
  region diagnostic. The two index panics compare the refusal class,
  not internal Rust unwrap text. The guard tests cover short output,
  malformed row widths and invalid charged versus unused owners.
  Six resizing paths now clamp their final growth to u32::MAX.
  Real multi-gigabyte columns and allocator exhaustion are unmeasured.
* **F2.** K now probes a byte-keyed name table and a growing table
  keyed by both span words. Equality compares the full keys.
  Bottom-up merge sorting replaces insertion sorting. See
  [paired measurements](oracle/cost-scale.csv) and
  [the analysis](research.md#cost-audit). Distinct names remain slower
  than Rust at 16,000 rows.

## Mutation and reproduction evidence

Run `./check.sh` with the environment described in README.md.
`build` and `replay` need no Rust source tree. The base check compares
all seven files with the newest numbered snapshot by content. They
matched 007. There was no stale entry for this group. No generated K
depends on Rust source during the build.

[The eight controls](oracle/cost-mutations.json) all failed on fixed
vectors. They cover tie order, root inclusion, the full span key,
same-length name collisions, first region, final declared owner,
descending byte order and a second handler after a nonzero start.
m5 and m8 now fail even without the application corpus.

The [seed-1 sweep](oracle/cost-mutations.tsv) tried 40 faults with two
jobs. The fast stage refused 33 by test and two at syntax checking.
The five remaining programs went through the generated differential.
One failed on node ordering. Of four initial survivors, truncated
instance width, name-table allocation failure and failed node binding
charge now fail focused tests. The allocation test repeats the
function with a one-byte arena budget on control and mutant. Only
the equivalent comparison in mutation-survivors.tsv remains. No
timeout is counted as a refusal.

The manifest hashes the compiler, relevant sources, scripts, vendor
inputs and report. The report identifies each mutated source by
SHA-256. Historical evidence is separate. Of 108 samples on
335a4d45, four old cost samples are superseded. The other 104 and
20 later samples retain their original pins. The historical source
hashes were reconstructed from the recorded revisions. Old compiler
binaries and individual mutated copies were not archived, so those
runs are excluded from current cost evidence.

The integration check requires the same failing names on both
sides, records the nonzero Cargo statuses and recovers tests skipped
after an abort. A new failure, missing assigned case or failing
dependent fails the comparison. The reach check derives entries
from the installed sources and checks the pinned adapter contents.
For each entry it suppresses K and separately invokes the original
stock witness after a successful K call. A successful stock witness
without the corresponding return trace fails the normal gate.
This substitution is at the witness process boundary. It does not
reimplement each Rust method in the ABI wrapper.

## Follow-up on omitted locations

After the cost repair, I moved token and dial classification, ordering,
and source-relative offset adjustment from Rust to
[the definition projection](queries/definitions.lsrk). The adapter
lends storage and commits the two returned counts. The new entry gets
the same return and bypass checks as the others. Its
[40-fault sample](oracle/definition-mutations.tsv) has 38 test
refusals and two syntax rejections. The first collector failed to
classify the invalid unary plus on sample 31. I reproduced the parse
error on that exact source, corrected the classifier and verified
the stored hashes. No timed-out or missing result is credited.

[The separate Forma comparison](oracle/forma.rs) covers one million
sources including 500,000 printed refusals. Rust still supplies
lowering columns and the validated Plan. The partial rows list these
dependencies. The driver has no implementation for the compile result
assertions in source_locations.rs. Calls to helpers there do not
credit the tests.

## Final comparison

[The recorded runs](evidence.json) include 169 passing K tests on each
of three arms and 119 Wasm vectors. Native and Wasm each had 2,472
Lean approvals and 1,885 residuals. All 40 entries rejected both a
skip and a stock substitution. All 198 corpus inputs agreed.

Stock and adapted Cargo each returned 101. The 48 assigned and 19
dependent cases passed on both. The same 116 other tests failed,
two were ignored and the same deep-whens test overflowed its stack.
The full CLI suite is still red. No rung 3 or adoption claim follows.
