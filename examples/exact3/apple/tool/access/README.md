# Accessibility and alerts

The six assigned Rust integration-test files export no public Rust items.
They remain the oracle. The table maps the private cases to their planned
K boundaries. A row here is an interface reservation. See coverage.csv
for checks actually reached.

| Rust cases and helpers | K entry | Lifetime |
| --- | --- | --- |
| accessibility.rs, socket_path and resident socket naming | at_access_socket | K formats the name into an exclusive window. The caller supplies the PID and fixture, adopts the prefix only on success and owns the temporary directory and stream. |
| Product screen, linked state reader, mixed images and hidden row | at_check_ios_plan, at_build_app_from, at_simulator_tree | Admission owns ordered refusals. The build retains the plan and bundle. Each launch owns a fresh report through comparison. |
| Reused accessibility and nested inline modals | at_simulator_launch | The fixture retains the compiled Swift probe until device teardown. |
| duplicate.rs, tagged buttons and nested containers | at_check_ios_plan, at_build_app_from | The fixture owns each authored variant and lends it through publication. XCTest owns its observations. |
| AutomationList and container seeds | at_access_visits | K selects the first visit report and resolves duplicate keys. The fixture owns probe output and expected IDs. |
| status.rs, inert gate reads and authored inert scene | at_access_inert, at_check_ios_plan | A case lends scene rows and plan bytes. K tracks ancestry and visit credit. The engine owns successive revisions. |
| Status device panic cleanup | at_simulator_fresh_named, at_simulator_step, at_simulator_delete | The job retains the fake child and device identity through cleanup. Rust owns unwinding. |
| Status announcements and receipt laws | at_check_ios_plan, at_access_posts, at_access_work | A fixture owns ordered rows. K owns phase, first failure, cold and ordinary work totals per call. |
| alerts.rs and action_duplicates.rs, native selection and Swift matrix | at_selection_alerts, at_selection_test_identifiers, at_access_seed | K borrows binding and code rows and stages the unique Swift replacement. Swift owns type checking. |
| Native comparison, resident CLI, stacked retirement and action buttons | at_check_ios_plan, at_simulator_tree, at_simulator_launch | One case owns its products, lease and ordered observations. The CLI and Apple frameworks own external actions. |
| test_identifiers.rs, outside reader | at_check_ios_plan, at_selection_test_identifiers, at_build_app_from | The case retains both sources and each publication until the external reader finishes. |

Use the lead's writer order and the unchanged sibling types. No shared
layout changes. Unavailable publications and observations cannot be inferred
from an admitted plan. A trap discards the private result.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and RUSTUP_TOOLCHAIN from the coordinator environment.
For a full comparison, point RUST_TREE at the pinned Exact3 checkout.
The driver needs Python 3.9 or newer, Node, Clang, a Wasm linker or
rust-lld, Git and the pinned Rust toolchain. A changed sweep also needs
kmutate. Cargo uses its offline registry and the original lockfile.

Run from the directory containing this README or invoke the script by
path. Use a dedicated target directory. Reports, logs, the disposable
Rust checkout and all build products go under ACCESS_WORK, defaulting
to the at_access subdirectory of CARGO_TARGET_DIR. The driver leaves
the source tree unchanged. The JSON files beside this README record
the last run. Compare new reports in the work directory with those
files before committing an update.

* `./check.sh build` builds and verifies the local K archive from the
  committed sources without the Rust tree.
* `./check.sh replay` runs the committed local and joined vectors on
  optimized native, ASan/UBSan, Pilot and Node Wasm. It needs the sibling
  groups listed in oracle/joined.py.
* `./check.sh` also refreshes the scratch Rust checkout, compares a new
  harvest to every committed vector, runs the generated corpus, validates
  or refreshes mutation evidence, and runs the stock and linked tests and
  bypass probes. The exit status checks differential agreement. Individual
  platform failures retain their exit status and output in evidence.json.
  Matching failures leave rung3 false. The stock and linked runs must
  have the same totals, exit status and failed test names for each target.
  A missing test report or an unexplained nonzero exit fails the check.
* `./check.sh mutations` verifies the local sweep hashes, running
  kmutate only for changed inputs. The fast pass runs the individual
  file's Wasm vectors. A survivor must also pass native, sanitizer and
  Pilot. Updated records go to mutations.json in the work directory.
* `./check.sh faults` tests five additional shared-owner mutations in
  scratch. It compares the unchanged Wasm replay first. The committed
  owner-mutations.json is reused only for the same graph, tests, runner,
  shared types and compiler. New records go to the work directory.
* `./check.sh graph` audits the pinned package inventory and builds every
  landed group with the lead's join on native and Wasm. The five Wasm
  smoke calls are the lead's catalogue checks. See whole-join.json.
* `./check.sh bench` runs the socket workload and writes baseline.json.

## Ownership and limits

Text arguments are borrowed UTF-8 with u32 byte lengths. Socket and seed
writers return positive published bytes, negative required capacity or
zero for invalid text or an absent or nonunique Swift anchor. Both
preflight the window. The scene reader consumes the validated eight-word
header and eight-word nodes described in vendor/scene/read.lsrk. The
debug walk returns a positive read count for a gated path and zero on
a missing gate, invalid row count or exhausted traversal.

Visits returns 0 for an absent key, 1 for a found u64 and 2 for invalid
text or a missing output slot. Status rows carry a four-byte little-endian
length before each string. The posts result is zero on success, 1 for
marker order, 2 for premature observations, or 11 through 19 for the
first wrong posting phase. Work publishes the cold count on success.
Errors 1 through 3 denote invalid digits, overflow and field count.
Errors 4 through 6 publish the over-budget triple, cold attempt count
or pair of ordinary totals. Pass the Rust overflow-checks setting as
the checked argument. Code 7 denotes a checked overflow in either the
per-row sum or its accumulation. The wrapping mode keeps the low 64 bits.
Code 255 rejects framing, encoding or short
work storage. These private outcomes are narrower than full Rust debug
messages. Counts use the pinned 64-bit Rust host's range on both targets.
The oracle turns code 7 back into a panic and checks that the output
window is untouched. For valid Swift strings, zero means a missing or
repeated anchor. The seed control restores the assertion on this result.
The generated ABI refuses lengths outside u32 before the call. There
is no chunked API for larger inputs. These private helpers use no floats.

The assigned Rust files stay byte-identical in both host suites. The
stock library is the oracle. Its temporary recording modules and copied
private helpers produce the vectors. In linked suites the other groups'
admission, selection, haptics and devices adapters call a common K archive.
The access helpers are differential implementations of private test logic.
The Rust tests still execute their own assertions and private helpers.
Rust also owns Contract compilation, the engine, plan projections, fixture
construction, command execution, Swift compilation and system effects.
External observations and complete product builds remain unavailable.

## Source counts

The five local implementation files total 241 K lines. Scaffolding covers
412 Rust lines in the oracle and benchmark, 12 Rust lines in the adapter
probe, 211 Python lines in the adapter, 637 other Python lines, 120 K lines
of private tests and 20 shell lines. Counts use wc -l and exclude generated
code, shared scripts, immutable vendor copies and original test sources.
