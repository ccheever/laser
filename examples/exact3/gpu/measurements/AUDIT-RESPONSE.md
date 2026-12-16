# GPU measurements audit response

The independent verdict was **VERIFIED WITH GAPS**. The reviewer found no
different answer in 114 edge records under either overflow policy. Two of
nine K faults survived. The reviewer confirmed frame_blocks.rs and
readback.rs at rung 2 strength. The hardware results below are local.

## Findings

1. **M2, exact launch tolerance.** `oracle/limits.lsrk` checks the stored
   submission, whole and device bits for both `launch 1 cold - - 0 0 0.0000005`
   and `launch 2 cold - - 0.25 0.5000005 0.25`. It also checks durations
   just below and above the first limit. `test_span_limit` fails when
   `gm_launch` uses an inclusive rejection. `test_span_panic_order` checks
   the order of competing failures for the same boundary.
2. **M8, largest finite submission.** `test_max_submission` parses both
   `1.7976931348623157e308` and `1.7976931348623158e308` as
   `0x7fefffffffffffff` and rejects `1.7976931348623159e308`. The strict
   less-than mutant fails. For both findings `oracle/generated.rs` also
   compares the public results and unwind messages with stock Rust.
3. **Metal unavailable on the review Mac.** `oracle/metal.py` checks
   for metal and metallib before the SDK-dependent builds. A missing
   tool records the affected consumers, examples and Metal admission as
   skipped on macOS. A broken explicitly configured toolchain raises an
   error. Neither compilation nor test failures trigger a skip. A simulated
   missing SDK exercised the skip routing and kept module and Vulkan tests
   enabled. The clean local run uses the actual SDK. No Linux run is claimed.
4. **Historical text.lsrk line 79 survivor.** Replacing `and` with `or`
   in a separate copy now exits 1 in `test_max_submission`. The fixed
   fault in `test_load_infinity` also distinguishes a finite but excessive
   load from `+inf`. The first returns status 8 and the second 3.
   Each mutation log now has a SHA-256 of the exact preceding TSV fields
   joined by tabs without a line ending. Added checksums protect the
   existing rows going forward. They cannot reconstruct the historical
   execution environment. The 12 unchanged files retain their earlier
   result hashes and pin. `oracle/provenance.py` verifies row integrity
   and checks compiler, joined K, runner, vectors and vendor fingerprints.
   An input mismatch marks the sample stale and cannot kill a mutant.
5. **Missing assignment path.** The reviewer used the brief's patterns.
   No port change was requested. The driver has no dependency on this path.

## Additional checks

- **M3.** Exact binary fractions 0.015625 and 0.046875 round to 0.01562
  and 0.04688. `test_decimal_ties` refuses the parity reversal before
  the wide replay is needed.
- **M10.** `oracle/controls.py` replaces the whole medians body with a
  Rust call, in addition to the 28 substitution controls. The initial
  result must equal stock and perturbing the K response must change it.
  The replacement loses that signal. Compilation errors do not count.
- **Cache identity.** `arms.replay` keys by ordered command arguments,
  runner bytes, pin and joined input. It checks the returned path, test
  names, statuses and arms. Changing a flag produced a different key.
- **Large retained input.** `stream.lsrk` updates shared K records and
  banks a row at a time. K selects backing lines by slot, ranks cores and
  formats the winning reason. The old cumulative input length no longer
  bounds Evidence. `oracle/retained.rs` compares stock and adapted work
  after 4,294,967,296 bytes of recognized rows with witnesses on both
  sides. A separate launch sends 4,295,032,859 bytes through the K
  decimal continuation, keeping 28 bytes. Its Rust control uses a shorter
  equivalent decimal. A separate high-memory replay in `oracle/large.rs`
  used identical full inputs for both implementations. It matched on a
  4,294,967,323-byte launch and all six work slots for a 4,294,967,387-byte
  record. All 134 harvested records also cross a split CRLF
  through the six public functions in each overflow configuration.
  One irreducible line, a giant diagnostic, or a combined output can
  still exceed a u32 slice. The two affected rows remain partial.
- **Base.** The five vendored files match snapshot 007. No stale entry
  applied to this port.

## Mutation record

The four changed input sets use seed 17, 40 faults each, two jobs and
a fast K replay before the longer one. The final samples in
`oracle/kmutate-response.tsv` have 142 refusals, 16 survivors and two
timeouts. The two nonterminating text mutations at lines 45 and 120
prevent the scan or the digit loop from advancing. Their native processes
were stopped after 252 and 168 seconds. The log classifies those runs as
timeouts even though kmutate saw a nonzero exit. Both failed again under
an eight-second CPU limit while the unchanged 14-case replay passed.

Across all 16 executable files, the current samples total 196. There are
174 refusals, two timeouts and 20 survivors. Five equivalent changes are
explained in `mutation-survivors.tsv`. The other 15 have named regressions
in `oracle/faults.py`. These include the capacity and verdict controls,
five admission guards and eight text cases covering separators, bare CR,
unsigned counts, decimal growth, carry and short output. The fixed tests
also cover the earlier stream and diagnostic misses. The final stream
sample rejected all 40 faults. Sample counts remain separate from the
fixed negative controls run by `./check.sh`.

See [REPORT.md](REPORT.md) for the clean comparison and
[BLOCKERS.md](BLOCKERS.md) for the remaining limits.
