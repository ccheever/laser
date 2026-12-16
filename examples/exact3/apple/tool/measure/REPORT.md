# Apple tool measure

Experimental partial port. No rung 3 or shipping claim. All work is
under apple/tool/measure. The Rust oracle, existing tests, shared
declarations and compiler are unchanged. The scratch comparison replaces
selected bodies only. See README.md for ownership by Rust item.

| Highest evidence | Files | Rust lines | Scope |
|---|---:|---:|---|
| 3 or 4 | 0 | 0 | No complete replacements |
| 2 | 3 | 1,012 | Partial launch, ratchets and recording |
| 1 | 6 | 1,344 | Replay of the original Rust cases, including native fixture probes |
| 0 | 10 | 1,442 | Incomplete or unavailable test inputs |
| Total | 19 | 3,798 | All assigned rows in coverage.csv |

A partial row counts the original file's length. It gives no estimate
of translated lines. The six replayed rows are launch_tests,
launch_device_tests, ratchets_tests, catalogue, check and reachability.
One configuration case that calls Rust TOML directly also runs as a K
vector. The failed proxy test reaches K and fails as on stock Rust.

## Checks

Use ./check.sh in the sourced environment. See evidence.json for the
compiler reported by LASER, the Exact3 reference and the individual
commands. The sourced binary reported 3214567e49a7c269f30b969994aa3e2fde1541a2
even though the COMPILER.md header named dc92ac9b. The pinned Rust
toolchain reported rustc 1.100.1. The group Lean build approved 1,807
of 2,945 sites and retained 1,138 runtime checks.

All 399 vectors and 10 private cases passed on native optimized,
ASan/UBSan with forced checks, Pilot and Wasm. Four original symbol
cases and two boundary cases passed in a separate native fixture
library. Its Lean build approved 29 sites and retained 59.

The final survey rejected 118 of 120 sampled production changes and
all 12 fixture changes. The remaining two guards have equivalent
outcomes on validated inputs. See mutation-survivors.tsv. The first
job survey reported “unexplained mutations” for the publication
guard and the moved recording guard. A new check changes one job
field at a time. The final run rejected all 12 job mutations.

The lead build joined 511 sources in 15 groups with 16,995 Lean
approvals and 9,699 residual sites. The repository check passed
budgets, 22 of 22 caps cases, issue formatting and 2,477 references
with zero errors or unchecked references.

The schedule benchmark alternates Rust and K over 100,000 complete
schedules. Median time across seven pairs was 2,360,250 ns for Rust
and 3,353,250 ns for K. K was slower in all seven. Peak process RSS
was 1,720,320 bytes for both. This measures schedule construction
including ABI calls. See bench.json for raw samples.

## Integration and blockers

The final linked run matched the control. The commands and full failure
sections are in integration.json. The host and product requirements
prevent an all-green run.

| Suite | Passed | Failed | Ignored | Filtered |
|---|---:|---:|---:|---:|
| exact-apple-tool library | 419 | 5 | 43 | 1 |
| launch | 6 | 0 | 0 | 0 |
| ratchets | 8 | 0 | 6 | 0 |
| exact-macos dependent | 128 | 0 | 77 | 0 |
| Each variant | 561 | 5 | 126 | 1 |

The library includes 22 measure cases. Twenty-one pass. The proxy
case reports “Swift has 23066 lines, ceiling 23000; reduce its source”.
The simulator framework case reports “SDK \"iphonesimulator\" cannot be
located”. Three generated world cases fail during the Metal build
with “unable to find utility \"metal\", not a developer tool or in PATH”.
The omitted termination test attempts to signal PID 1 outside this job.
The other integration binaries of this large crate were outside this
paired run. Passing a dependent suite does not establish that every
test reaches a replaced body.

The ten rows at zero have these limits.

* Five of six launch integrations exercise the linked path. The sixth
  compiles Swift LaunchMark directly. The Rust test compares its output
  without invoking a measurement function.
* Five ignored tests in ratchets and one in requests depend on real
  device builds, prepared catalogues or host archives. Two active
  requests tests use the linked K symbols parser. The ignored tests
  were left ignored.
* check_main expects optimized session and development archives and
  prepared example binaries. The core, generic_core, generic_used and
  used runners include host.rs and invoke CoreEngine::product directly.
  The engine port is partial. The images runner needs the missing K
  images-shown snapshot implementation. These seven standalone files
  have no measurement calls to redirect. Compiler-built host symbols
  from these programs have not been replayed.

The remaining source work needs the products builder, real phone and
filesystem operations, full process and pipe continuations, evidence
serde and diagnostics. The callback boundary still treats the whole
arm as one host operation. Rust sequences the ledger IO and obtains
live bundle attribution. Diagnostics for malformed TOML differ. Retry
of the name buffer is covered. Interrupting a running phone child,
very large inputs, exact allocation failure and full host cleanup
are unproven. These gaps independently prevent a complete row.

## Earlier failures

The initial offline control lacked ibex-bc. The game workspace lacked
dispatch2. One locked fetch per missing workspace restored those inputs.
The unmodified ratchet filter then passed six and failed the proxy
case above. The first broad control passed 418 and failed six with
“package collision in the lockfile” for exact-canvas from two trees.
Separating the Cargo target fixed that collision. An Xcode-selected
probe failed with exit 69, “You have not agreed to the Xcode license
agreements.” The default tools remained selected.

The first direct TOML import failed “base_toml failed certify no_alloc,
base_toml_sorted failed certify no_alloc”. A scratch join worked.
An early Wasm fixture failed “stack frame size (100656) exceeds limit
(65536)”. The fixed fixture now borrows 128 event rows and keeps its
entire input. The first six symbol helper checks reported BoundsTrap
and passed after checking remaining width. Early mutation runs exposed
truncated JSON and CR-only suffixes. Two looping mutant children were
stopped individually. The final driver bounds each mutant Node process
to five seconds. See research.md and the lane BLOCKERS.md for details.
