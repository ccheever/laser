# Contract CLI targets

The group is **partial at rung 2**. The Rust pin is
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The lane supplied K
`3214567e49a7c269f30b969994aa3e2fde1541a2` and rustc 1.100.1.
[Evidence](evidence.json) combines the individual check stages run
against those pins. The physical line counts match the brief. The
lead ledger includes a final empty segment for each Rust file.

| Highest verified rung | Files | Physical Rust lines | Ledger lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2, partial sources | 3 | 3,244 | 3,247 |
| 2, replayed tests | 2 | 1,284 | 1,286 |
| 3 or 4 | 0 | 0 | 0 |

## Current comparison

The full check used K 3214567e and the pinned Rust tree.

| Run | Contract passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| Stock | 2,275 | 116 | 4 | 101 |
| Adapted | 2,275 | 116 | 4 | 101 |

Both runs passed all 22 assigned tests and all
19 dependent tests. The failure lists
matched by name and multiplicity.

| Module | Generated rounds | Fixed replays | Sampled faults refused |
|---|---:|---:|---:|
| admission.lsrk | 1,000,000 | 171 | 12/12 |
| tags.lsrk | 1,000,000 | 152 | 12/12 |
| metadata.lsrk | 1,000,000 | 111 | 12/12 |

The 1,500 calls include 1,062 from child processes.
The 11 additional Rust tests passed. The original trace and path
corpus has 609 comparisons. Across all joins 1,048 tests passed
on optimized native, ASan/UBSan and Pilot, and 1,048 passed on wasm32.
Lean approved 2,385 library sites with 827 residual
and 3,839 Wasm test sites with 878 residual.
The prior 116 recorded mutations passed input validation.
The compiler wrapper rejected 68 source controls across
34 adapter entries before invoking rustc.

The admission round compares plan suffixes, portable and relative paths,
scoped names, stable numeric ranges, pointer escaping, declaration calls
and events, and sidecar JSON. Its declaration probes use both call and
event shapes on every round. A generated round does not cover every
other entry in this group. In particular, the program still uses Rust
for raw sidecar input, compiled call extraction, package resolution,
manifest inspection, graph loading, file access and full semver errors.
The single-loan size limit remains open. See [BLOCKERS.md](BLOCKERS.md)
and [research.md](research.md) for reproduction details.

The loader rounds compare local tag and legacy conflicts, their ordered
diagnostics and spans, completeness and path component spelling.
The loader stand-in supplies the same scope and syntax loans to the
original method and the adapter. Rust still walks the syntax tree.

The metadata rounds compare module, interface and provider projections.
Empty output on invalid typed inputs tests rejection routing. The
original serde decoder supplies the error text. Arbitrary JSON config
payloads remain borrowed through their platform and setting keys.

## Changes by source file

* module_targets.rs now uses K for initial saved sidecar encoding,
  SHA-256, operation and event filtering, declaration membership,
  provider reply selection and Unix path components. The missing
  package lookup and declaration lease touches 705 lines.
* sources/preflight.rs now uses K for local tag errors, completeness,
  operation and package lease selection, and path component spelling.
  The live graph loader and observation lease touches 706 lines.
* preflight.rs now uses K for module, interface and provider rows,
  grants, appended local operations, config metadata and requirements.
  The inspected manifest and error loan touches 185 lines.

The counts describe the mixed spans listed in [BLOCKERS.md](BLOCKERS.md).
They are not counts of translated lines. All three source rows remain
partial. Both assigned Rust test rows remain replayed.

## Earlier measurements

* The [benchmark](oracle/bench.txt) compared 39 paths over seven
  batches of 195,000 calls. The median was 9.67 ms for K and 8.44 ms
  for Rust. The summed output capacity was 1,132 and 1,271 bytes
  respectively. These samples include allocation and foreign calls.
  They exclude whole-process memory and other admission work.

The original staged repository check passed all four groups including
22 budget tests and 2,373 references in 66,406 tracked files.

## Earlier integration failures

| Cargo run | Contract passed | Failed | Ignored | Assigned passed | exact-agent-mcp passed |
|---|---:|---:|---:|---:|---:|
| Stock, two threads | 2,275 | 116 | 4 | 22 | 19 |
| K adapter, two threads | 2,274 | 117 | 4 | 22 | 19 |
| K adapter, serial | 2,273 | 118 | 4 | 22 | 19 |

All three earlier commands exited 101. The full comparison failed. Stock
failed tests in it, llp1248_wave1, pages, ported and vnext.
The adapted suite also failed to create a Linux file watcher in
`regressions::interrupted_publication_recovers_before_retrying`.
An independent call to inotify_init1 reproduced errno 24. A serial
preflight retry passed 76 of 77 cases. The full serial run additionally
hit the five-second timeout in
`action_related::action_arguments_cannot_grow_untyped_parameters_through_a_call_chain`.
The logs and exact messages are listed in [BLOCKERS.md](BLOCKERS.md).

The isolated watcher test subsequently passed. All 77 preflight
tests then passed together on the adapter without any change to the
tests or the host limits. The isolated action test hit its existing
five-second limit twice on the first input, reporting
`action parameter inference did not terminate: a{i}`.

The isolated stock Cargo action test passed in 0.35 s. A paired
run then used the same unchanged Rust test executable with each CLI
at its compiled-in path in scratch. Stock timed out on `[a{i}]` and
the adapted CLI passed all four inputs in 0.28 s. The comparison
records both outcomes and the CLI and test binary hashes. The timeout
is intermittent on both sides. These retries do not erase either
full-suite result.

## Remaining work

K owns the admission checks, provider decisions, entry decisions,
component traversal, operation selection and diagnostic production
listed in [README.md](README.md). End-to-end Rust replacement requires
the packages, manifest, imports and graph owners listed in
[NOTES.md](NOTES.md). No implementation for those groups was available
on the integration branch. Rust retains file and declaration resolution,
serde refusal details, loader state, source locations, saved admission input
and map codecs, verification of carried entries, installed file checks
and the rest of the version parser. The stand-ins cover only the tested
boundaries. None of the three source files is complete.
