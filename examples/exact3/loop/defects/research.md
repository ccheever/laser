# Experimental defects port

The named baseline is repeated validation of the ordered defect table from
the pinned checkout. Both optimized implementations borrow decoded UTF-8
fields and return the same diagnostic tag. Measure elapsed ns per batch,
alternate order, repeat Rust as a noise control, record peak process RSS
and retain raw samples. Exclude fixture loading and compilation. Neither
validator allocates in the measured loop. No shipping decision follows.

The private directory and graph examples suggest keeping loans explicit and
only committing a prefix after checking capacity. No code was copied from
them. The Unicode scalar and whitespace tables come from base snapshot 007.

[observed] All 84 pinned rows and 96 seeded rows matched on all three
arms. The additional test covers refused bytes and a capacity miss. The
first stock census run in an indexed scratch tree failed the workspace
inventory assertion (oracle/stock-failure.log). The other 49 cases passed.

[observed] The first paired run (oracle/bench-first.csv) measured medians of
9.78 ms Rust and 109.69 ms K for 168,000 field checks. Linux peak RSS
of the shared process was 17,664 KiB, so allocation effects cannot be
separated. Rust can short circuit. K also validates every text loan.

The table scan uses packed LoSpan values in declaration order. It retains
first ownership of a seed across all rows including malformed ones. The
quadratic scan trades storage for comparisons with small tables. The escapes
constant and debug writer were adapted from units/escapes.lsrk and the
first part of units/diagnostic.lsrk with local names. The paired test
harness records the table, witness, classification and judgment arguments
in a scratch copy of the Rust module. It retains one vector per distinct
call, including stopped and unavailable runs. A separate stock run has no
probes. The SHA-256 archive uses the unmodified base snapshot.

The generated native comparison matched 1,000,000 seeded rows and
1,000,000 composed byte streams against the linked Defect method and the
private witness function copied verbatim into the oracle. The adapter run
using the catalog, step calls and record encoder retained the stock 53/54
result. An initial sweep accepted eight changes, including Unicode debug
escaping and an unavailable exit mismatch. Tests now exercise the short
write, literal, combined flag and escape cases. The new sweep refused
all 40 sampled changes across rows, observation, shape and format.

[observed] The lead's joined TOML library includes schema 9. K now
reads the table on both the CLI and deadline paths. It also drives
the candidate phases, orders cleanup, compares revision observations
and requests the publication operations. The exact failures and
counts remain experimental. The generator compares 1,000,000 TOML
documents, including nested values and bad strings, against the linked
Rust crate. It does not cover every serde input representation. The
first bypass trial accepted an empty prefix on the positive fixture,
since the fixture's matching line also started with the empty string.
The other-seed fixture now refuses that fault.

## What the tests can establish

The host output and defects table are separate byte loans. An offset
into the first cannot name the second. The K prefix, witness, log
tail, Unicode debug and JSONL writers use exact lengths. A u32 slice
cannot represent a single allocation above 4 GiB. Extracting generic
serde visitors and a capturing closure from a Rust consumer into the
K ABI is still a gap. Operation 2 narrows the callback surface but
does not replace the target guard or the measurement service. No
direct exact-piece-table API occurs in this source.

The interruption path needs the set of executed keys, even after
the unit and platform have been deduplicated. A refused lookup
produces a record without inserting a run. Reusing the refusal after
an interruption gives the wrong status. Step 3 now tracks one
execution byte per row. A separate cancellation test checks that
abandoning a build request before starting it does not invent an
acquired guard. One seeded fault changed a successful phase result
to an error while preserving the full set of callback flags. The
phase test now requires final status and release as well.

The census target tests its own scanners in Rust. Only the calls it
makes into the defects module and the runner are evidence about this
port. The stock and adapter use an indexed export with no historical
parent. They report the same 20 findings in the workspace census.
Keep the full output in oracle/stock-failure.log. The separate Git
fixture creates its own history. No test source was changed.

## Joining the modules

At 9103dc16d5 the top-level inventory check stopped on
`AssertionError: ('inventory', 'rows in both ledgers')`. A separate
scratch staging of the lead's joined graph covered schedule, process,
inventory, policy, storage, units and defects. Both release Lean builds
approved 6,970 of 13,443 sites, leaving 6,473 residual on each. One
three-arm graph test passed. The Wasm probe round-tripped 89 records
with 503 fields and the seven group spans. This checks module assembly
and record transport. It does not exercise other groups' services
through this adapter or resolve the duplicate inventory.

## Timing after the phase changes

[observed] On the last bash check.sh bench run, the medians across
nine pairs of 168,000 checks were 9.76 ms for Rust, 100.59 ms for K and
8.19 ms for the Rust noise control. Peak RSS for the combined process
was 20,736 KiB. See oracle/bench.csv. The large spread on the shared
host and K's boundary checks limit this comparison. The K path remains
slower on this workload. These timings do not measure command execution
or whole-table parsing.

## Execution results under compiler update 7

The pre-change rerun used 3214567e. The 396 three-arm cases, 390
Wasm cases, 3 million generated comparisons and 22 adapter controls
are saved in oracle/pre-owner.json. The compiler pin was already the
one requested in the steering note. No retained implementation, test
or mutation vector changed in the previous nine sweeps. The new
owner sweep is independent. Its input hashes include the shared
types, text and digest modules, driver, tests and execution vectors.

The old runner built a Rust Table from K's decoded spans, packed the
strings again, stored Result<UnitRun, String> for each selected key
and cloned strings into a Rust Record. The new runner passes K the
original spans. Its empty slots are initialized byte and word loans.
K picks the slot, writes LoDefectsRun and reuses the process buffer.
K now handles cleanup precedence, signal and exit bits, the optional
digest, judgment, failure length, witness span, LoDefectRecord field
selection and final JSONL together. The host writes each finished
line in order and retains the backing allocations until the job ends.
The Rust projection for the private timeout test exists under cfg(test).

A public record type can cross a K call. The single-row local array
of imported LoDefectRecord worked without an extra declaration. A
short loan returns required lengths before the caller advances the
step. The separate size of a stored diagnostic matters for a present
but empty error. The raw captured stream can contain malformed UTF-8.
It is hashed without conversion and only valid witness lines survive.

The added generator uses the pinned Rust judge, classify_run, tail and
witness bodies verbatim in the oracle executable. It uses the linked
Rust Defect and Record types. It compares all header words, refusal
and digest bytes, each witness, signed exit status and the final JSONL
line. Output flags cover errors, deadlines, successful and unsuccessful
commands, unavailable status, missing bytes and cleanup failure.
The observations are synthetic. Neither a million generated commands
nor a million Git checkouts were run. There are no float parameters
in this group's entry points. The existing duration check mirrors
Rust Duration addition, which checks overflow even in release builds.

The direct adapter entry list fell from 22 to 19. Witness extraction,
classification, hashing, cleanup messages and JSONL encoding now run
inside K. Capture and emit are the two new calls. A wrong diagnostic
length escaped a control that checked only a substring. The contract
now checks that full message and the after-call control overwrites
the diagnostic bytes. The ABI trace checks completed entries against
the direct call list. It compares the stock and adapter traces with
equal original test outcomes. Each entry also has an early exit and
a separate corruption of the successful result in the generated binding.

The first 40-fault sweep left two survivors. The added all-flags case
refuses the change from flags greater than 255 to greater than or equal
to 255. In the repeated sweep the Wasm stage refused 39 faults. The
three-arm replay accepted the remaining change. The private array
helper always receives a slice of length one. Its weakened precondition
is equivalent on all reachable calls, as recorded in mutation-survivors.tsv.

The separate joined check at 31a620780c staged the seven landed
groups with the lead's joined.py functions. Both release builds
approved 7,028 of 13,529 sites, leaving 6,501 checked at runtime.
The three-arm record test and the Wasm probe passed for all 89 records,
503 fields and seven group spans. The full lead driver still fails at
the inventory assertion recorded above.
