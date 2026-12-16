# Store web A research

## Checksum baseline

[observed] The first independent replay of the A prefix passed 84 split
CRC vectors in all three arms and on Wasm. Both targets approved 461 of
737 Lean sites. The initial benchmark in [oracle/bench.txt](oracle/bench.txt)
measured 4.778 ms median Rust and 4.867 ms K for eight 1 MiB inputs.
The repeated Rust median was 4.818 ms. The combined child peak was
10,752 KiB. Both paths reuse one allocation and return a scalar. The
process peak includes runtime overhead and cannot isolate either kernel.

[observed] An isolated repeat with the final A build used the same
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

## Reproduction and misses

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

## Automatic mutation survey

[observed] The clean `./oracle/sweep.sh` run on the committed vectors
seeded 40 faults per implementation file on compiler 3214567e. It
refused 358 of 360 with zero timeouts. The [nine reports](oracle/sweep)
record the source line and substitution. The two
[unchanged results](mutation-survivors.tsv) both occur in layout.lsrk.
The binary search returned on equality one line earlier. The extra clamp
would assign 4092 when end already equals 4092. The survey is a sample.
It does not establish that every possible mutation will be caught.

The committed compressed vector SHA-256 is
`0a4d2bba421fc95c22f40f7e185dd8c396a8423f1f7321567ef2cd953f9709ae`.
Run `python3 -B oracle/sweep.py oracle/sweep/*.tsv` in A to verify the
recorded lines, counts, result classes and equivalence list.

## Integrated result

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
