# Independent audit response

## Round 3 on 3214567e

### F1. Mutation evidence

The old key allowed a sweep from a different compiler. The new
`mutate.digest` includes the compiler pin, SHA-256 of both tool
executables, mutation and parity drivers, replay generator, module
list and vendor contents. The per-file input also includes the
implementation and its transitive test closure. The check verifies
the recorded compiler independently. The changed scripts and vendor
inputs invalidated all twenty old keys, including the ten from 9d7587d8.
Each fault runs a short fixed replay before the remaining focused
vectors. Both stages require all three arms. See `rung2.sweep_inputs`
and `rung2.kmutate` for hashes and counts.

### F2. Dependencies

The cost text helper and API types and viewport now match their
engine sources. The viewport needs the API byte copier. Its source
file also uses the arrival, clock and wire modules, which need three
more base modules. All are unchanged copies. The check compares
every vendored file with the newest base content or its upstream
engine source. The snapshot label alone cannot override the bytes.

### F3. Panic order

On the exact six-phase input and changes [1, 2, 1], the first probe
reported the expected `no subject has a layout entry` and the actual
`attempt to add with overflow`. K now sums kinds first, checks layout
and then the attempt count, and only then sums work. The Rust adapter
reproduces the assertion text, including both count operands.
`test_cc_panic_order` separates the competing faults. `cc_edges`
calls the public interfaces with the reported case in checked builds.
`reading.py` extracts the stock algorithm with its pre-JSON map and
compares values and panic strings on the case and 200,000 generated
phase lists for each of the four independent overflow and debug
assertion settings. The compiler wrapper reads explicit overflow flags.

### F4. Bypass controls

`bypass.py` disables individual bindings in the real adapter. The
judge tests cover the entries called from the judge fragment, including
`cc_judge` and `cc_verdict`. The facts probe exercises `cc_grid`.
Hello exercises `cc_metric`, `cc_example` and `cc_complete`. K now
chooses the initial decode through the example entry and processes
its result through the completion entry. Notes exercises `cc_row_count`.
Each isolated run must fail at the disabled binding with code 9165.
The suite, build and all-example controls remain separate.

### Input limits and opt-in tests

Source edits now use bounded windows. K specifies how many bytes to
consume, preserves a suffix for a crossing anchor and remembers
previous matches. A single Rust str guarantees UTF-8 across windows.
The generator compares whole and segmented edits with the pinned
functions on the same eight million cases. The Notes count parser
can continue across chunks and the list writer uses full-width ids.
The launch decision distinguishes an eight-byte literal, so the first
nine bytes determine it for any argument. The phase classifier receives
a character-aligned prefix longer than any recognized label. Verdict
prefixes over one MiB use a one-byte placeholder that the host replaces
with the supplied name only if K emitted a diagnostic. Tests exercise
these paths with small windows and synthetic full-width positions.
The check does not allocate a four-GiB source or environment variable.

The suite compares stock and adapter outcomes by test name, counts
and exit code, and checks the known table diagnostics. Both stock
failures remain recorded. Each NaN comparison uses the result class.
All other floating results retain bitwise checks, including signed zero.
The additional settlement record moves the Notes take counter and
transition state into K. Engine capabilities still live on the host.

### Further mutation results

The first Notes sweep accepted changes to the scene-refusal prefix,
the type prefix and the missing-node suffix. The replay now checks
all eighteen line tags and the repeated Notes sweep rejected all
eight faults. A changed sign guard also escaped when the first token
was always a plus. A test now begins with a digit and rejects a plus
in the following chunk.

The source tests now cover an undersized state, an empty anchor,
the consumed length after a first-only match, and duplicate loop
anchors without duplicating the button. Separate probes test both
steps for the two list modes. Reversing the independent steps can
produce the same final output but changes the public step result.
The full list and short-write tests also check the output on either
side of a row boundary. The sticky short write and the exact 2^53
metric threshold have equivalence arguments in mutation-survivors.tsv.

### Verified outcome

On Linux the full check exited zero. All 238 K tests passed on
optimized native, ASan/UBSan, Pilot and Wasm. All 56 bypass controls
and 15 audit faults were rejected. Of 480 sampled changes, 470 were
rejected and ten were equivalent. No sweep timed out. The original
suite passed 25 enabled tests per workspace, together with ten
supplemental tests, eight examples and five profiles. Both sides
passed four of six opt-in cases and failed the same two table cases.
The release runs matched 115 functional law cells, three product
plans, 28 counter refusals and all 15 live heap readings. No dependent
package exists at the pin. The coverage ledger retains 13 complete,
five replayed and twelve partial files.

## Previous audit history


The check runs the committed K tests on optimized native, sanitizer,
Pilot and Wasm builds. In addition to the per-file kmutate samples,
`oracle/audit.py` reapplies the six reviewed changes in isolation.
It requires a failure from the named test for each one. The native
`cc_edges` probe calls the public Rust interface in both workspaces
with debug assertions and in release. The evidence records both runs.

### F1. NaN floors (M14 and M15)

`test_cc_audit_floor` feeds four NaNs, checks the first floor of 4 and
the later floor of 1 in the trace and exercises both finite thresholds
and values above them. In `oracle/edges.rs` the real Flat and Residual
brackets must both accept those readings. NaNs are distinguished by
class. The measured floor outputs are finite and compared bit for bit.

### F2. Per-node charges (M11)

`test_cc_audit_per_node` gives one attempt at each size, changes of
1, 2, 4 and 8 and charges of 1,000, 2,000, 4,000 and 8,000. It checks
the normalized charges themselves. Raising the last charge to 10,001
must report a failure at the final size. The native probe also checks
the passing case with the original Rust judge.

### F3. Extra wire data (M13)

`test_cc_audit_floor` accepts four six-word records and refuses the
same buffer followed by one zero word. The internal K wire requires
exact consumption. The caller handles the public slice contract in F5.

### F4. Insertion and signed limits (M2 and M6)

`test_cc_max_insert` refuses an insertion into u32::MAX rows before
writing. At u32::MAX minus one the insertion is legal and reaches the
writer, which reports short storage. The loop is now bounded by the
output loan. Two mutants that disabled its early exit made the first
run traverse billions of rows, so I stopped that run and added checks
at the loan length and one row beyond it.

M6's wrapping subtraction is the correct release operation. I adopted
it and seeded the inverse change to checked arithmetic. The
`delta_wrap` test rejects that change. Checked mode independently
rejects the overflowing pairs. See F7 for the public entry points.

### F5. Extra public readings

Before the fix, the five-reading probe passed in Rust and the adapter
sliced a 125-word buffer at 4,294,967,295. The adapter now packs only
the first four readings and checks the refusal sentinel before slicing.
The fifth reading has infinite input and an inconsistent revision count.
The check requires identical results with and without it. Both builds
also require a panic on three readings.

### F6. Unicode counter keys and values

The original scanner differed on both reported examples. K now trims
decoded scalars using the shared whitespace table. The replay covers
NBSP, EM SPACE, IDEOGRAPHIC SPACE and a zero-width space which must
remain part of a key. `oracle/generated.rs` compares a million generated
counter strings with Rust, including numeric errors. `oracle/limits.rs`
compares the table with Rust on every Unicode scalar.

### F7. Overflow and scene history

The old release calls trapped on both delta pairs and three phase
sums. K now distinguishes wrapping arithmetic from the checked debug
mode. Kind and billed-total accumulation have independent overflow
checks. The probes cover repeated and different kinds and an exempt
kind. A sum in an unused category cannot cause the other query to fail.
The same review found overflow traps when widening a layout at i32::MAX
and adding one instruction to u64::MAX. K now follows the caller's
build profile in both cases. The public presentation probe preloads
each Sample total at usize::MAX and compares the partial state after a
debug panic and the wrapped release state.

`cc_capacity` grows the ordinal table geometrically. `cc_walk` rebuilds
from history only on growth and checks the tree before adding new IDs.
The adapter uses the same K map for side keys, controls, hits and
renumbering. A second K map indexes the current items. The history
test and native limit probe check reuse, lookup and a bound on rebuilds
for 8,192 one-node frames with 4,096 distinct IDs.

### F8. Negative controls and vendoring

`oracle/bypass.py` substitutes defaults for the vector run, requires
a specific early-return error from the test suite and each executable,
and interrupts build requests and source rewrites separately. A failure
to compile a test or example cannot satisfy the control. The launch
example uses its baseline argument.

The stale list named number and radix at 003. All five files already
matched 006 when checked and were recopied from it. `oracle/vendor.py`
prints matching snapshots and requires the newest one for each file and
the snapshot marker. Appending a byte to a scratch copy of number.lsrk
failed the check. A detached crate can set BASE_SNAPSHOTS to the
checkout's base/snapshot directory.

### Additional mutation

A change from `end < s.len` to `end <= s.len` in the scene reference
scanner survived the first sample. Two new inputs end at the last
digit of `node: 9` and at the space in `header: `. All eight sampled
changes to classes.lsrk then failed their replays, including this one.

The final 19 mutation reports contain 449 sampled changes. The tests
refuse 440. The other nine are equivalent for the reasons recorded
in mutation-survivors.tsv. None timed out. The repeat of classes.lsrk
and the complete native, sanitizer, Pilot and Wasm replays use the
new scanner inputs.

### Rerun scope

The compiler advanced from update 3 to update 4 during this audit.
The full rerun uses 9d7587d8. The suite overlaps the Rust integration and
K mutation runs after the library, replays and generated comparisons.
The reviewer's timed-out cold build was on macOS. A Darwin-only
compiler wrapper removes the incompatible lld selection reported there.
This rerun is on Linux and cannot verify that linker or macOS timings.

The original Rust tests are unchanged. The two ignored table failures
remain failures on each side and the check exits nonzero after recording
them. The crate has no dependent at the Rust pin. The ledger leaves
mixed implementations and platform-specific tests partial.

### Work beyond the reviewed rows

The separate release replay now matches all 115 functional cells,
28 expected hardware-counter refusals and three product plans. It
exposed a body-length discrepancy in all four Notes layout samples.
K now requests the uncharged reply on that path. Restoring the charged
request fails `test_cc_requests3`. Both previously untouched test rows
are partial at rung 1. The Linux probe cannot establish macOS cost
or product-link results.

The last full check passed 193 tests across optimized native,
ASan/UBSan and Pilot and all 193 Wasm replays. All 12 bypass controls
detected the missing calls. Each workspace passed 25 enabled tests,
nine additional Linux cases, eight examples and four of six opt-in
tests. The two failures are in table.rs at 414 and 764. The recorded
failure details agree apart from elapsed time.
