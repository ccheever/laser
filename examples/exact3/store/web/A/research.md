# Store web A research

## Checksum baseline

[observed] The first independent replay of the A prefix passed 84 split
CRC vectors in all three arms and on Wasm. Both targets approved 461 of
737 Lean sites. The initial benchmark in [oracle/bench.txt](oracle/bench.txt)
measured 4.778 ms median Rust and 4.867 ms K for eight 1 MiB inputs.
The repeated Rust median was 4.818 ms. The combined child peak was
10,752 KiB. Both paths reuse one allocation and return a scalar. The
process peak includes runtime overhead and cannot isolate either kernel.

[observed] An isolated repeat at 9dd4637fb5 used the same
source hash as the integrated library. [Raw pairs](oracle/bench-final.txt)
gave medians of 4.733 ms Rust, 4.788 ms K and 4.784 ms Rust repeat.
The combined peak remained 10,752 KiB.

[inferred] These shared-machine samples do not establish parity. The
measurement exercises the IEEE eight-byte loop on x86-64. It says
nothing about multipart overhead, CPU instructions or store latency.

## Partition fixtures

[observed] The expanded Rust collector uses the unchanged crate dependency
and private format module. It reads the pinned SplitMix64, head and layout
constructors. The first 287 tests agreed across all four executions.
The crate's cases cover duplicate generations, a damaged newest root,
missing head slots, 136 and 137 files, an unhydrated list, 2,408 short
CRC slices and two 1 MiB slices. The large inputs use the same generator
in 1 KiB windows. K has no persistent loan between windows. The replay
also includes the first difference from the seeded CRC-32C substitution.
The fixed input tests alone leave many private capacity guards untested.

## Host operations

[observed] The lead's shared codec adapter supplied the field projections.
Its ordinary CRC-32C loop used portable bytes, its observed one invoked
a Rust function over a whole slice, and IEEE used a host fold. The A
adapter drives a K cursor for both polynomials. K selects each byte or
word request. Only the instruction consumes the CPU feature token.
A 16 KiB wide update uses the K-selected table loan, then the scalar
suffix. The host still allocates that loan, converts result ownership
to Rust Vec, provides clock spans and keeps per-thread cells. Native
hardware is outside the compiler surface. See the lane blockers.

[observed] The initial seeded comparison matched one million trials
(seed 12757605542406254605). Ordinary integration passed 347 crate tests,
three allocation tests and 106 dependent tests. The test-only scalar
IEEE table remains the unmodified independent comparator. This evidence
covers x86-64. Simulated IEEE hardware replies check the request protocol
on this host without exercising an ARM processor.

## Boundary follow-up

[observed] The first automatic sweeps accepted 3 CRC, 12 manifest,
4 header, 11 layout, 16 slot and 8 head changes. In particular a
mistaken 17-byte divisor still returned the correct sum for a 16-byte
input. Both table and scalar recurrences agree unless the test corrupts
a table entry. A Rust-corrupted wide table now distinguishes the two.
Short output buffers are tested directly because Rust's Vec interface
cannot represent them. Other additions include a six-run manifest,
a sealed non-native selector, a mismatched class member, high store
bits and a full set of frozen/live segment boundary cases.

[inferred] The former slots version loop needed an exit guard to
avoid advancing the final cursor beyond u32 on a near-4 GiB loan.
Counting from the last present byte makes every offset representable
and gives useful small tests for the last unit. This follows the
fixed-width guidance of LLP 0041.004, Conversions. The final partial
header is inspected when it has all 16 bytes.

## Reproduction and misses at 9dd4637fb5

[observed] The lead's vendor/api and vendor/files and shared types
supply this group's dependency prefix. The join uses their exact text.
There is no new external library or missing dependency stand-in. The
new local helpers are checked integer reads, entry capacity, form and
table size selection, instruction operands, a copy into an output loan
and the IEEE cursor. Existing K includes both CRC tables and constructs
the additional CRC-32C tables. There is no build-time Rust table extractor.
The combined 97-source crate program passed `laser check` with four
modules and zero diagnostics. The A prefix is the scope of the Lean
counts and the native library in [evidence.json](evidence.json).

[observed] 377 tests passed the optimized native, sanitizer and Pilot
arms, then Node running release Wasm. Lean approved 496 of 787 sites on
each target, leaving 291 checked at runtime. The final generator matched
all 1,000,000 comparisons again. Its random coverage is of codecs and
slots. It does not generate arbitrary processor or observer traces.

[observed] The initial hand-selected fault run stopped with
`RuntimeError: negative control survived: node oracle/refuse.js $TMPDIR/fault_ieee_index.wasm`.
Adding misuse cases had included both multipart cursors in that suite.
A first-match edit changed the earlier CRC-32C function, whose normal
transitions have their own suite. The two IEEE index edits now start
at the declaration of sw_a_ieee_next. The repeat rejected all 91
faults after successful Wasm compilation. Both IEEE edits failed
test_sw_edges_work_3. The supplementary automatic survey also needed
an exactly eight-byte CPU word, an exactly 16-byte header loan and a
zero-byte read at the end of the input.

[observed] The native integration depends on Unix processor feature
APIs. A simulated alternate CPU fixture passed 379 tests in the three
arms, including the original host's answers. The harness keeps both
when a feature query differs. On a host lacking CRC instructions the
bypass control disables the CRC-32C cursor. This simulation does not
exercise ARM instructions or verify the host adapter on that machine.

[inferred] The two meters cover different work. The native CRC-32
counter includes enclosing sums even for a rejected slot. READ_BYTES
classifies direct CRC-32C dispatch. A self-summed header inside the
K codec calls the K table directly. The original Rust header calls
checksum and opens a separate span when observing. Such internal
calls cannot provide the same per-thread processor and clock trace
through this ABI. The integrated observation test exercises log
extension, so it cannot establish nested span parity. All three source
rows remain partial. The reference CRC32 constant in the scratch adapter
is compiled only for the crate's independent test comparator.

## Automatic mutation survey at 9dd4637fb5

[observed] The clean `./oracle/sweep.sh` run on the committed vectors
seeded 40 faults per implementation file on compiler 3214567e. It
refused 358 of 360 with zero timeouts. The nine reports recorded the source line and substitution. The two
unchanged results both occurred in layout.lsrk.
The binary search returned on equality one line earlier. The extra clamp
would assign 4092 when end already equals 4092. The survey is a sample.
It does not establish that every possible mutation will be caught.

The compressed vector SHA-256 at 9dd4637fb5 was
`0a4d2bba421fc95c22f40f7e185dd8c396a8423f1f7321567ef2cd953f9709ae`.
Run `python3 -B oracle/sweep.py oracle/sweep/*.tsv` in A to verify the
recorded lines, counts, result classes and equivalence list.

## Integrated result at 9dd4637fb5

[observed] The A-only overlay kept every Rust test unchanged. The
ordinary run passed 347 store, 3 allocation and 106 web-host cases.
The observe build passed 348, 3 and 106 respectively, including the
processor form of log record extension. Running the ignored set
separately passed all 100 store and 41 web-host cases. No scheduled
name was missing. These are overlapping builds. The nine cases in
the three assigned Rust tests are included in the ordinary run.

[observed] All 55 exports had test-only bypass guards. Disabling the
IEEE cursor, CPU instruction request, wide table constructor, head
selection or layout writer separately failed its selected Rust case.
All selected cases passed with the corresponding K call enabled. The
ordinary CRC comparison serves two of the controls. The scheduled
suite used the same A library. An earlier scheduled run ended with
`signal: 15, SIGTERM: termination signal` when superseded by the
bounded version scan. The final run exited successfully.

[observed] After merging the integration branch, the 97-source join
still passed with zero diagnostics. The A prefix, vectors, compiler
and Rust pins, six coverage rows and all 91 targeted mutant sources
matched the recorded run. These results cover A only. No Rust store
owner outside the assigned modules is credited here.

## Ownership follow-up on 3214567e

[observed] Before the edits the full check reproduced the evidence at
9dd4637fb5. The pre-edit and post-edit builds used the same compiler.
The same shared types and eight vendored files remain in the join tree.
They match the lead's dependency revision
75f76676771f20c0c0b0fccd000f112a7cb17cd1 byte for byte. Six of those
files are implementation modules. No base dependency or float parameter
appears in these six Rust paths.

[observed] In native/mod.rs the adapter used to select a Rust byte range
from a K index and re-enter K for the root's layout. sw_a_open_slots
holds 182 words in a local fixed array, reads the selected unit and
returns a complete root alongside the original projection and layout.
The same call charges the enclosing sum even on a failed read. The
private output loans take 207 and 707 words. The adapter only projects
the successful results. The existing SwSlot and SwLayout definitions
belong to the frozen crate interface.

[observed] In format.rs the initial register, raw checksum changes,
entry capacity and width checks moved into K. A value can end beyond
the u32 extent of the key loan. sw_a_decode_extent examines just the
header and key and checks the value against a u64 total. sw_a_window
keeps non-final windows aligned to both slot and wide table boundaries.
The private cases use logical lengths and small windows. They do not
allocate a multi-gigabyte Rust Vec. The 4,096-word mutable table needs
a 16 KiB loan that survives updates. K requests the size, builds it,
modifies it and reads it. The caller owns its backing until drop.

[observed] In format/native.rs the request state now includes a u64
part index and offset. K selects the checksum polynomial, initializes
the accumulator, consumes the raw processor reply or updates in software,
and advances the count. The adapter lends a window at the requested
position. An instruction request contains the register and operand.
There is one host operation per CPU instruction. The measured IEEE
table loop does not cover this overhead.

[observed] The three failing probes are under [repro](repro). A part
list cannot cross the ABI as nested slices. Lending one part at a time
works for that limit. The processor instruction and thread-local meter
probes still require host facilities. An observer span inside a K
header operation cannot yet be reproduced. The rows stay partial.

## Follow-up survey and timing

[observed] The edited files initially accepted three substitutions.
In format.lsrk at 192 the deletion flag was ignored on the large-value
path. In work.lsrk at 186 a root was decoded as a head, and at 210
a software update used the unused processor reply. A large deleted
value, a selected root with two runs and a distinct unused reply now
reject these changes. The repeat refused 40 of 40 for each edited
file with no timeouts. Seven reports from the same pin were retained
after comparing the old source, effective tests and drivers. The
aggregate remains 358 refused and two equivalent changes. Each report
has its own hash and compiler pin in [sweep-pins.json](oracle/sweep-pins.json).
The revised compressed vector SHA-256 is
`522ac6571ccc35e94b29280e4ca80fd433cbb16fe71b1621280b3d3a3f5bc9cc`.

[observed] The [isolated repeat](oracle/bench-steer.txt) used the same
joined K bytes as the full run. For eight 1 MiB IEEE sums, medians
were 4.860 ms Rust, 4.973 ms K and 4.830 ms Rust repeat. Combined
child peak RSS was 10,752 KiB. Load varied across these samples.

## Adapter checks

[observed] The response audit reads the installed entry list and
checks it against [the probe recipes](oracle/r9). The probe runs
both the stock operation and the installed operation. Changing the
designated successful K response must change the observed answer.
Each separate substitution binary calls the adapter and returns the
stock result. The audit requires a failure naming that entry and
that K call. On x86-64, 55 entries matched and all 55 substitutions
were refused. The ARM IEEE update was inactive. The feature query,
Rust enum construction and private ABI helpers have no independent
codec entry. A probe covers one response for its chosen input. Other
branches rely on replay, generation and integration.

[observed] Converting the recipes to columns initially damaged four
Rust closures. The compile step reported `expected one of ... found l`
and stopped the check. The parser now requires exactly three fields
and the four closures retain their bars. Earlier probes had also caught
a stale sw_decode_entry target and an overflow check incorrectly applied
to a meter reset. The overflow comparison now runs the same work calls
with checks enabled and debug assertions off, then with both settings
reversed. Each build matched all 12 results, including the meter value
after a caught panic. K reports a carry. Rust follows the build's
overflow policy before publishing the updated cell.

## Full check before the independent audit

[observed] On Linux x86-64 all 414 cases in 32 suites passed native-o3,
native-asan-ubsan, Pilot and release Wasm. Lean approved 554 of 863
sites on each target, leaving 309 runtime checks. The million generated
trials at seed 12757605542406254605 matched the unmodified Rust oracle.
The generator also checks selected roots and layout words, meter charges,
entry extents, full-width offsets and CRC replies. All 105 targeted
mutations built and failed their expected suite.

[observed] The ordinary build passed 347 store, 3 allocation and 106
web-host tests. With observe it passed 348, 3 and 106. The 100 store
and 41 web-host scheduled cases matched the exact ignored set.
All nine assigned Rust tests passed. The adapter guarded 67 K exports
and five targeted skips each failed a previously passing Rust test.
The refreshed 97-source parent join passed with four modules and no
diagnostics. See [evidence.json](evidence.json) for the group commands,
host, pins and individual outcomes.

## Audit follow-up on 3214567e

[observed] The reference writer can produce a list reference that its
reader rejects. The original Rust loan conflated `None` with a present
root whose file is zero. Only the latter should write an unhydrated list
with count one. On the original K, the new root and head regressions
failed on the three arms and the six controls passed. The revised writer
takes one extra word after the file rows and tests that word before
both validation and emission. With the old adapter projection restored
in isolation, the entry control again failed at the writer assertion.
The reader still refuses this slot, as Rust does. The [audit response](AUDIT-RESPONSE.md)
gives the exact cases and controls.

[observed] The layout sampler changed with the K text. It first accepted
`end>4092` replaced by true, `n>SW_LISTED_FILES` changed to an inclusive
comparison and an unconditional table write. The new edge cases reject
all three. The two previously sampled equivalent changes were absent
from this sample. The current [reports](oracle/sweep) contain 360 refused
faults and no timeouts. Layout, slot and format use the changed shared
layout suite. The remaining six reports are unchanged. The compressed
vector SHA-256 is
`6ad681ae031641ded9ee3a4f313a9003244aa7ea3a9cdeee367c8af22d00abd7`.

[observed] The [benchmark rerun](oracle/bench-audit.txt) used the same
K source as the clean checkout. For eight 1 MiB IEEE sums the median
was 4.941 ms Rust, 4.931 ms K and 4.954 ms Rust repeat. Combined peak
RSS was 10,752 KiB. These timings do not measure layout encoding.

[observed] The clean-clone run after the fixes passed 425 cases in 32
suites on all three arms and Wasm. Lean approved 556 of 869 sites with
313 residual on both targets. Both million-trial streams matched Rust.
All 107 targeted mutations failed the expected suites, including the
two new writer mutations at test_sw_layout_20. Integration passed 456
ordinary, 457 observe and all 141 scheduled cases. The entry controls
matched 55 answers and rejected 55 substitutions. All 24 overflow
checks and five bypass controls passed. See [evidence.json](evidence.json)
for the actual compiler, host, interpreter, commands and input hashes.
