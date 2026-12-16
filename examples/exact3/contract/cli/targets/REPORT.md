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

## Checked

* All 11 local and 11 provider cases passed and contributed a nonempty
  trace. The 1,500 calls include 1,062 from CLI subprocesses. The
  11 supplemental and internal Rust tests passed. The fresh capture
  matched all 570 committed call pairs. The public oracle matched
  all 39 admission paths.
* All 614 K tests passed on optimized native, forced ASan/UBSan, Pilot
  and wasm32. These include the 609 Rust comparisons and five K tests
  of failure and private state. Lean approved 1,785 sites in the
  library with 758 residual and 2,483 in the Wasm test build with
  809 residual.
* The checks rejected 80 sampled changes in 20 K implementation files
  and 36 targeted changes with no survivors or timeouts. The latter
  required failing comparison assertions. The [recorded inputs](oracle/mutations.json)
  include hashes of the K, shared files, vendors, vectors and comparison
  scripts. The hash verification passed.
* The [benchmark](oracle/bench.txt) compared 39 paths over seven
  batches of 195,000 calls. The median was 9.67 ms for K and 8.44 ms
  for Rust. The summed output capacity was 1,132 and 1,271 bytes
  respectively. These samples include allocation and foreign calls.
  They exclude whole-process memory and other admission work.

The staged repository check passed all four groups including 22
budget tests and 2,373 references in 66,406 tracked files.

## Integration

| Cargo run | Contract passed | Failed | Ignored | Assigned passed | exact-agent-mcp passed |
|---|---:|---:|---:|---:|---:|
| Stock, two threads | 2,275 | 116 | 4 | 22 | 19 |
| K adapter, two threads | 2,274 | 117 | 4 | 22 | 19 |
| K adapter, serial | 2,273 | 118 | 4 | 22 | 19 |

All three commands exited 101. The full comparison failed. Stock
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
typed deserialization, loader state, source locations, saved admission
and map codecs, verification of carried entries, installed file checks
and the rest of the version parser. The stand-ins cover only the tested
boundaries. None of the three source files is complete.
