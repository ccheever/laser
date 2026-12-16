# Computed group response to the independent audit

The counts and implementation descriptions in this response describe
the audit at commit 8466ec430c. The subsequent page integration is
documented in [REPORT.md](REPORT.md) and [research.md](research.md).
Its four new mutation results are recorded separately by file in the
same ledger. The earlier samples for twelve files retain their original hashes.

The review confirmed both source rows at rung 2 and reported no wrong
answer from the unmodified implementation. Both rows remain partial.
The exact scope is in [coverage.csv](coverage.csv). The full command
is `./check.sh` from this directory. [REPORT.md](REPORT.md) gives
the integration outcome, including the upstream failure.

## 1. Replace the stale mutation sample

I withdrew the previous count. The 23 of 24 figure described a subset
of six files. The old 48 rows had two survivors and no complete set of
matching inputs. None of those rows contributes to the current count.

All 12 implementation files were sampled again after the common replay
changed. The [table](oracle/mutation-sample.tsv) has four mutations per
file. Of 48 mutations, 47 failed a named test and one is
[equivalent](mutation-survivors.tsv). Decimal digit formatting sees
a magnitude below 2^63, so turning on signed formatting cannot set a
minus sign. The insertion code behind the previous ordering survivor
is gone.

Run `./oracle/sweep.sh *.lsrk` to reproduce the sample. It uses two
jobs, a focused development Wasm replay first and the full release Wasm
replay on any survivors. The positive control runs on an unchanged
copy. The [run index](oracle/mutation-runs.json) gives the seed, pin,
input hashes, table digest and actual failed test for each refusal.
The decimal sample uses seed 2. Seed 1 changed a range token to
`0..<=zeros`, which failed to compile. The recorder rejected that
run with `No executed test failure`. An earlier equivalent change at
the maximum coefficient also occurred in that discarded run. At
2^63−1 a binary64 candidate cannot round to this odd integer at the
tested precision. Appending decimal zeros would require an odd
significand of at least 2^63−1. Both paths refuse it.

Early survivors led to tests for a malformed UTF-8 argument on
either side, stray bytes with zero declarations, row 72 at the
diagnostic separator, the short grid prefix buffer and two exponent
clamps. The final exponent tests cover both signs, 9,999, 10,000 and
the boundary at 2^63. Two independent mutations removing clamps
both failed `test_lc_computed_exponent`.

## 2. Refuse stale samples and require real test failures

From the corpus directory, with TMPDIR and the tool environment set,
run `PYTHONPATH=oracle python3 -B computed/oracle/samples.py`. The
full command calls this after writing the Rust comparison. It verifies
the entire joined source, individual imports and vendors, manifest,
compiler pin, vectors, tests, 15 driver files and four recorder inputs, result rows and the
survivor list. It also checks the inputs again before accepting a
completed sweep. A run overlapping a test edit failed with
`Sweep inputs changed during run` and was repeated. The first full run
reached the ledger while the final sweep was running. It exited 1 with
`Stale mutation sweep for session_driver.lsrk (tests)`. I reran the
whole check after that sweep finished.

I changed each of six fields separately in scratch copies of the
ledger. The compiler, joined source, test helper, compressed vectors,
group driver and individual vendor cases each raised
`Stale mutation sweep for computed.lsrk` with the changed field.

Group replay now calls the shared test validator directly, bypassing
the old 40-second CPU cap. The mutation driver records the edited line
and a named exported test only on a false result, failing ABI status
or Wasm trap inside the call. A signal, timeout, build error or loader
error cannot supply a witness.

## 3. Catch the operand swap during replay

The recorder now includes 29 agreement pairs, up from 17. Rust accepts
`agree("1000000", "999995")` and rejects `agree("-0", "-2e999")`.
I replayed the pairs with the tolerance based on the browser value.
Six comparisons failed, including both requested pairs. The unmodified
code passed. Both inputs are also named witnesses in `./check.sh faults`.
The full command still runs the million-input grammar comparison.

## 4. Remove single-arena and single-output limits

* The small tree path still uses shared node storage. Above 64 nodes
  K uses first-child offsets and parent links in caller storage. Above
  65,536 nodes or 1 MiB of text, the adapter lends one parent and its
  u64 cursor at a time. Replay checks 66 nodes, malformed shapes and
  indices beyond 2^32. The native comparison exercises both paths on
  a 166-node tree and forces the large path with multibyte text.
* K builds 256-row property pages and uses stable bottom-up merges,
  retaining the last duplicate. This takes O(n log n) key comparisons
  in place of ordered insertion. The adapter splits oversized tables
  and follows K's comparisons on successive key windows. Replay crosses
  a page at 258 rows. Native probes compare one million maps and an
  8,303-entry case with repeated and common-prefix keys against Rust
  BTreeMap.
* The repeat parser and writer use u64 positions across borrowed windows.
  The native stream test checks 4,295,098,367 emitted bytes against the
  repeated period and final track of Rust's two-track expansion. It
  retains one block at a time. Million-input comparisons exercise
  windowed agreement and repeat parsing. The 22 larger adapter cases
  include decimal tokens, wide diagnostics, grid tracks, browser
  batches and percentage output.

These tests exercise the boundaries without allocating hundreds of
millions of nodes or declarations. They do not measure peak memory for
a multi-GiB Rust String. Rust still owns the final allocation, typed
parent stack, outer page merge, large grid traversal and assembly.

## 5. Environment and integration

The Linux run used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.
The check uses the supplied compiler, Rust tree and build directories.
It compares the six vendored base files with snapshot 007, the two
corpus copies and both layout/unit modules with their owners.
No stale base entry applied here.
Replay in a separate scratch copy with LANE_ROOT and RUST_TREE unset
passed 1,104 tests. The Wasm arm ran under Node. No Darwin rerun is claimed here.

The stock paragraph-edge fixture still blocks a green integration run.
The two test-only modules have no dependent exercising them. The 18
browser cases still require pinned Chrome and Ahem. The K library
accepts supplied observations. The live typed layout interface, private
percentage transport, browser JSON and process I/O remain external.

## Further work on the two partial rows

The adapter now lends raw line height inputs. K resolves numeric
inheritance and calls the layout/unit owner’s saturating conversion.
The recorded inputs exercise fixed and unitless precedence, truncation,
saturation, both infinities, signed zero and NaN. The differential tests
one million pairs of binary32 inputs against the original Rust reader.
Since this changed both joined K and the recorded fields, I refreshed
all twelve samples. Each refusal is checked against the exact replacement
text, including comparisons that occur more than once in the same line.
Deleting a witness or changing its recorded line in scratch copies each
raised `Missing test witness`. The remaining provider operations are
listed in NOTES.md.
