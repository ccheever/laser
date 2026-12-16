# Session launch audit response

The review used Exact3 fa6a2bcc and compiler 3214567e. The coverage
review stands. Two source rows remain partial, five test files are
replayed and origin_module.rs has no credit. The group owns eight
distinct paths in GROUPS.tsv. A scan of coverage.csv files under
examples/exact3 found each path exactly once.

## 1. Reproduce the comparison

Run `./check.sh all` for the complete differential. The phase logs give
progress, and evidence.json records commands, exits, durations, pins,
case counts and failed Cargo output. The Rust tree is copied to private
scratch. `./check.sh rung2` stops before building the CLI and running
both Cargo suites. It regenerates the Rust answers, compares them to
all 97 committed records and runs the generated comparisons, ABI
checks, targeted faults and sweep validation. The sweep samples
themselves are separate, as required by the fleet CPU limit.

The first fresh run through rung 2 took 211.4 seconds here. The generated
scene run found 389,126 absent, 210,898 present and 399,976 error
results. It compared 123,819 gaps by bits and 1,370 NaNs by class.
Both signs of zero are compared exactly. The harness also checks a
million close results, a million inputs per byte operation, a million
stream operations, a million suite operations and 100,000 queue changes.
It tests panics independently of debug assertions.

## 2. Give all a meaningful exit status

A zero exit requires all K and reference stages, stock parity and every
bypass control. A failing Cargo test still appears in the output and
sets integration_passed to false. The full session suite remains red.
The paired comparison checks the CLI build, nonempty test results,
exit codes, test hashes, passes, ignores, nested results, failure names
with multiplicity and presence of every assigned case. The linked
examples must also reproduce the frozen answers and the origin tail.

oracle/parity.py changes a failure name, removes a run, inserts a build
error and removes an assigned case. All four must be rejected. In a
separate scratch copy, replacing the closed_ok branch with false made
`./check.sh all` exit 1 during Laser tests. M04 independently checks for
two completed case failures. The stock session failures cannot mask
that error.

## 3. Guard coverage

oracle/audit-seeds.tsv contains the twelve review changes. The Wasm
runner executes the entire suite for every seed including the group's
original 32 other seeds and the two later wait cursor changes. It records individual failed names and requires at least
two distinct failures for each reviewer mutation. A compilation failure
does not count. The first 136-case run produced these counts.

| Seed | Failures | Independent check or boundary |
|---|---:|---|
| M01 | 3 | borrow_second and earliest_stamp cover fractional and integral negative times |
| M02 | 33 | digest first byte |
| M03 | 2 | end_95 joins unconfirmed and pending with no refused edit |
| M04 | 2 | end_96 gives a close failure precedence after a successful run |
| M05 | 15 | equal and inconsistent counts |
| M06 | 2 | stream_recycle reuses a detached slot |
| M07 | 2 | walk_last_level admits the penultimate depth and refuses the last |
| M08 | 5 | eight and nine bytes, including the replacement colours |
| M09 | 35 | wrapping multiply on digest inputs |
| M10 | 2 | compile_exact checks the full identifier and an extended prefix |
| M11 | 2 | wait_day checks one day and the adjacent deadlines |
| M12 | 2 | exhausted serial stays terminal |

All nine files received new samples because the shared vectors changed.
The fast stage checks each focused program in Wasm. Candidates that
pass it must run the joined Pilot, optimized and sanitized tests. The
353 samples yielded 350 refusals and three equivalent programs with
proofs in mutation-survivors.tsv. The fingerprints now include sweep.py
and sweep.sh, the renderer, source assembler, report parser and runner.
oracle/audit.py checks the survivor list against the ledger.

## 4. Separate concurrent runs

oracle/run.py gives each invocation its own build, reference tree and
temporary files. A short, exclusively created socket directory keeps
Unix paths within the Darwin limit. Concurrent Cargo runs lease distinct
target directories to protect the mutable Cargo example binaries.
Reports use atomic replacement. Set LAUNCH_EVIDENCE to preserve separate
reports for simultaneous runs from one checkout. The fresh full run
overlapped a K-only run with a missing RUST_TREE and a deliberately
faulty copy using the same target root. The K-only run passed all four
arms. The faulty copy failed independently.

## Other observations

* Rust TextColour::of uses BTreeMap. Two insertion orders of a repeated
  key produced #aabbccdd and #11223344. The new replace_93 and replace_94
  cases failed before the change. The flat K projection now searches
  backward. The live cursor sees unique keys from the map.
* The adapter replaces the body of digest, retaining its Rust name.
  The first 64 KiB goes to ses_launch_digest. Remaining bytes go to
  ses_launch_extend, including when the intermediate hash is zero.
  The Rust FNV body remains the oracle. Large error fields are copied
  through bounded loans with u64 offsets. Exact identifier checks borrow
  at most the full name and one extra byte. Tests cross 2^32 in offset
  arithmetic and exercise actual fields up to 1 MiB. No 4 GiB allocation
  was made.
* The actor now uses index.lsrk, a compressed binary trie with stable
  slots, rank counts and at most 64 branch decisions. Detach does no
  table shift. oracle/streams.rs checks both the older sorted API and
  the trie against BTreeMap. It also forces short-loan retries on
  16,384 insertions and removes the entire table in order.
* Both base files match snapshot 007 byte for byte. The build performs
  this check before replay. No third-party Unicode or math tables are
  involved. The remaining Rust serde, engine, callback, native payload
  and provider work is explicit in coverage.csv and BLOCKERS.md.

The full fresh staged checkout completed in 883.117 seconds with exit 0.
Both Cargo packages ran twice. The session failures matched exactly.
The dependent passed all 14 tests on each binary. All 42 early binding
returns, eight public skip and discard pairs, the private suite controls
and the four parity challenges were rejected.


## Follow-up on partial lib.rs

The retained wait cursor now lives in queue.lsrk. Two additional
tests exercise a complete scan with tied and earlier deadlines, slot
retirement and invalid inputs. The queue sweep alone was refreshed.
All 40 changed-file samples failed the fast stage. The other eight
samples retain their original keys. The current four-arm suite has
138 cases. All 46 targeted changes, including all twelve reviewer
changes, were rejected. A separate clean run with RUST_TREE absent
passed, and the M04 copy returned exit 1 with end_5 and end_96.
The independent retain_mut model compared 1,090,353 visits. See
research.md for the actor contract and comparison details.

The follow-up clean run completed in 750.575 seconds with parity true
and integration_passed false. It rejected 43 early ABI returns and the
private digest and suite bypasses. Both public skip and discard were
rejected for all eight changed entries. The optional origin-control
command ran concurrently in a separate Cargo target. Each process
fixture variation passed the pinned assertions on both binaries.
The unchanged fixture still timed out. Its row remains untouched.
