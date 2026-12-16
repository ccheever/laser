# Response to the independent packages audit

This response covers the 12 assigned Rust files at fa6a2bcc0b30. The
compiler is 3214567e49a7c269f30b969994aa3e2fde1541a2. Keep shipping
Rust. See [coverage.csv](coverage.csv) for the file boundaries and
[REPORT.md](REPORT.md) for the final counts and open dependencies.

The clean run passed 824 checks on each of four targets, refused all
59 named K faults and passed 148 linked tests. The run observed all 39
required ABI returns. All 39 binding fallback controls failed as intended.
The 3,000-source discovery medians were 146.24 ms for K through the adapter
and 177.52 ms for Rust. The 95% interval for the paired K/Rust ratio
was 0.74–1.09. This leaves parity unresolved.

## F1 — cache admission

The compiler help grammar and fixed driver inputs now include
`-explicit-module-build -cache-compile-job -cas-path` followed by U+2029.
The pinned predicate returns false. Each of the four required flags
is also omitted individually. A positive case contains all four with
mixed whitespace. Deleting only the last predicate now fails
`audit_m7`. The targeted native run failed driver cases 56, 78 and
100 in its reduced test file. See [compiler_job.rs](oracle/compiler_job.rs),
[driver.rs](oracle/driver.rs) and [faults.py](oracle/faults.py).

## F2 — exact directory names

The Rust recorder in [filesystem.rs](oracle/filesystem.rs) now exercises
both case-sensitive and case-insensitive trees. At the top level,
Frameworks is skipped while Framework and FrameworksX are visited.
A nested sub/Frameworks remains visible. The case-insensitive fixture
returns c.swift, b.swift and e.swift in Rust path order. On a sensitive
volume the lowercase directory contributes d.swift too. Changing the
length check to greater than or equal to ten now fails `audit_m8`
on both recorded trees. The initial native run failed cases 26 and 27.
The live driver also checks those names at different depths and
[scale.rs](oracle/scale.rs) builds the five paths on the host volume.

## F3 — directory and interface work

The production driver passes a single completion to K. It never
reconstructs a transcript. K controls the next effect, containment,
hidden entries, cycle and duplicate handling, errors and publication
order. A collision yields a handle to borrow the prior path for exact
comparison. K requests growth and the driver lends a larger slot array.
A bottom-up merge emits one selection at a time using 64-bit indices.
The host owns path buffers, the iterator stack and system calls. SDK
entries use the same protocol. The eight-word transcript path remains
for fixed oracle inputs. Its final ordering also uses merge sort.

The interface driver gives K one 16 KiB read or write at a time.
Equality checks borrow up to two chunks. One source file remains in host
memory until the comparison or write completes. The live tests advance
both read and write offsets through 2^32, exercise interrupted reads,
unequal data and short writes. No 4 GiB allocation was attempted.
[Scale measurements](evidence.json) include discovery and SDK entries
at 200, 1,000 and 3,000 files, 120-deep nesting, aliases and three
interfaces up to 4 MiB apiece. The tests compare each result with the
pinned Rust function on the same paths. See [research.md](research.md)
for the paired estimates and allocator limitations.

## F4 — reproducibility

The reviewer stopped after 18 of 49 seeded faults. The [first post-fix run](scale-first.json)
finished all five integrated stages, 57 deliberate faults, 775
tests per target and 38 observed returns. The final run used a clean
Git archive of the Apple tool and base from bdc5b216b2, the pinned
Rust tree and an existing offline Cargo target. LANE and LANE_ROOT
were unset. The default check compares regenerated Rust vectors,
requires complete named test reports, checks Wasm exports, and runs
the linked archive. Each hand fault tries its affected Wasm cases
first. An unexpected build error earns no credit. See
[evidence.json](evidence.json) for the final run, including the extra
requested-view cases. This host runs macOS. Linux was not exercised.

## F5 — recursive layout

[extra.rs](oracle/extra.rs) builds shape A with bytes x and optional A
field a. The call argument, view property and view command take f of
type A. The reference includes the outer bytes field and stops before
another recursive copy. Changing the depth guard from < to <= now fails
both `audit_m10` and `audit_m10_views`. The targeted native run failed
case 3 in the call subset and case 4 in the view subset. The default
check harvests both outputs from Rust and replays them independently.
In the full replay numbering, the first failures for m7, m8, m10 calls
and m10 views are test_at_297, test_at_531, test_at_121 and test_at_122.
The evidence pairs each name in refused with its entry in fault_tests.

## Additional findings and controls

* The fixed route comparison exposed an invalid-output sentinel for
  a control character accepted by the original Rust writer. K now
  handles JSON escapes for all ASCII controls. The pinned route
  generator compares one million map and callback sets with Rust,
  including long strings, repeated substitutions, escapes and Unicode.
* [bridge.rs](oracle/adapter/bridge.rs) returns errors for invalid
  output requests, overflowing sizes, allocation failure and changed
  lengths. The host challenge covers the sentinel, i64 minimum and
  2^32. Staging growth now saturates at u32 maximum. Infallible
  interfaces still require validated input. Ordinary single-frame
  schema, argv and emitter buffers retain the binding's u32 limit.
  The directory index also requires one addressable slot array.
* The fresh return ledger checks every installed forwarding symbol.
  [returns.py](oracle/returns.py) compiles normal and bypass variants
  at each binding in a single executable. Both call K. The bypass
  returns the expected scalar after a test-only perturbation. The
  normal variant must reflect the perturbation and the bypass must
  fail by name. The controls use recorded answers and primitive
  operation expectations. [challenge.rs](oracle/challenge.rs)
  separately changes actual bytes through the host route writer,
  URL schemes, pump, registry, calls and views. The remaining host
  bodies rely on the source pin plus observed calls and comparisons.
  The binding controls do not prove that every host caller consumes
  every byte.
* [Mutation samples](oracle/audit-samples/README.md) cover the
  changed implementations and vector sets. Of 45 sampled changes,
  43 failed after adding live containment, error operation and exact
  fit cases. Two schema mutations are equivalent. Both explanations
  are in [mutation-survivors.tsv](mutation-survivors.tsv). The
  historical samples keep their original pins and receive no fresh
  credit. All four base files match snapshot 007 and the seven
  module schema files match the integrated copies byte for byte.
* The next partial file was local.rs. K now filters requested views,
  validates generated tags and reports the first absent declaration.
  The new generator compares the original selection loop and view_tag
  on a million cases. An initial bounds trap for a one-byte ID was
  fixed by testing length before matching the local/ prefix. The row
  remains partial for access, loading, commands and release data.
