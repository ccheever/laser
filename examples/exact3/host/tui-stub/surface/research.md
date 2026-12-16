# Surface and wire observations

## Sources of answers

The stock harness compiles the two contract literals from
tui_integration.rs. Its 17 signature queries include misses and
parameter order. The frame probe uses the surface ID in the test and
a real Ibex VM, SurfaceStore and JS calls. It checks 45 presentations
and 22 mount guards. The terminal provider supplies the parsers, byte
counts and failure text. The adapter passes the validated fields to
the Rust store. K handles saturation, malformed UTF-8 and precedence
when more than one option is invalid.

There are 32 steps in a live registration, staging and retirement
trace. Recorded observations include the store generation before and
after, wake count, callback digits in invocation order and a dropped
acknowledgment during staging. Six invalid JS calls supply diagnostic
strings. Detached buffer diagnostics and short descriptor loans have
direct K tests. A second VM reports five Object.keys sequences covering
the top-level methods, a handle, capabilities, geometry and a present
acknowledgment. K chooses the names, opcodes and field order. The host
installs the functions and reads live values.

Wire cases use a hand-built Plan from the stock PlanBuilder. Each
successful argument conversion round-trips through the reference
encoder. The 96 K assertions cover tag decisions, scalar reply bytes,
lists and records, and nesting through depth 64 and refusal at 65.
The admission tests compare error classes. Rust still formats and
prefixes conversion errors. The linked probe also checks transient
root balance after a missing record field and an invalid list item.
K supplies every reply extent with the Plan writer in an internal
arena, including the header for each nested value. Rust traverses the
VM, performs coercions, maintains roots and accumulates the extents.
The argument decoder was replaced in the next step below.

The generator compares one million keys, one million inputs for each
of format, raster and fit, and one million UTF-8 wire strings. It
compares valid input to the provider and refuses invalid UTF-8 before
passing it to any Rust str interface. The full check includes two
million more phase and overlay comparisons. Input streams share atoms
and seeds. The same raw input can contribute to multiple comparisons.

## Failures and changes

The first signature mutation pass reported two survivors. The comparison
`end<start` changed to `end<=start`, and the input name validation changed
to false. Empty names and malformed names with a different query now
exercise both cases. The final pass refused all 40. Four frame mutations
preserve the same saturation or short-loan result. See the reasoning in
the root mutation-survivors.tsv.

The initial frame challenge stopped at
`ValueError: too many values to unpack (expected 1)`. A mutation
pattern occurred in two modules. Every explicit mutation now names
its target module and asserts a single occurrence there.

The first listener test reported
`[LSR1003] Error: cannot .take_mut(...) on read-only Slice`. Repeating
edit for each parameter corrected the loan. The minimal source and
full diagnostic are in the root BLOCKERS.md.

A separate Cargo check of the scratch adapter was stopped during
dependency compilation. The full Cargo builds exercise the same code.
A hand-assembled scratch probe then printed
`error[E0432]: unresolved import crate::tui_abi` after replacing the
harvest source. Appending the generated module in the scratch probe,
as the full driver already does, fixed the import. The unchanged and
adapted packages subsequently returned identical answers.

## Limits

All provider files are unchanged. No replacement VM, collector or
terminal store was synthesized. JS effects, host memory lifetime and
the aggregate traversal remain with the Rust adapter. Fault injection
does not exhaust VM allocations or prove behavior under arbitrary
reentrancy. No surface or wire file is reported complete.

## Integration milestones

The first signature run passed 53 cases per arm and 31 explicit faults.
An isolated frame compile reported LSR0102 for base_find, base_padded
and base_encode64. Adding the unchanged snapshot 006 codec and radix
helpers resolved all three. The frame run passed 60 cases per arm. The
session run reached 63, wire conversions 74 and property order 76.
The last run also passed 76 on Wasm, refused 50 explicit faults and
matched the same 15 named integration tests before and after adaptation.

## Incoming Plan bytes

The checked-in Plan values modules are copied unchanged. Their
plan_value_decode consumes one value, exactly like the Call.args reader.
A remaining suffix is legal. The stricter plan_value_from_bytes would
incorrectly reject it. The outer list supplies the parameters in order.
Any other value occupies one slot. K checks arity, owns the decode
arenas and writes the roots followed by each node's adjacent children.
The argument table contains tags, lengths and numeric bits or offsets
into child or text loans. The adapter retries a short loan using the
measured sizes. Only a successful call publishes the result. K releases
the temporary stores on return. The VM adapter traverses the columns
and still reconstructs a Plan value for Debug formatting on mismatch.

The stock Plan reader supplies 28 new cases. K checks exact consumption,
error tags and arguments, arity, child order, scalar bits, text, short
loans and retries. The comments record the VM answers from the
unmodified crate. The adapter run must reproduce these bytes, including
the public diagnostics. A seeded million additional comparisons use all
tag bytes, truncated payloads, malformed text, noncanonical booleans,
both sides of the count and depth limits, repeated subtrees, arity
mismatches and trailing data. The generator compares both error operands
and every published column. This brings the lead total to eight million
generated comparisons in each combined check.

## Decoder reruns

The first Wasm build failed before execution.

    Lean certify gate failed on `cases` (731 residual site(s)): tui_args_case (function 329) failed Lean cutpoint check, test_tui_args_decode (function 343) failed Lean cutpoint check

Moving the comparison loop into a helper taking the count explicitly
passed Lean. The next Node run printed `Error: laser_test_tui_args_decode`.
The ABI status was 0 and the result byte was 1. Memory grew from
327,680 to 393,216 bytes while the decoder was running. The stale JS
view's length fell from 1 to 0. The harness now takes a fresh view at
the same address after every call. The same Wasm binary then passed 78
tests. The check continues to require both the status and the result
byte on every test.

One kmutate sample of the original text writer reported
`SURVIVED args.lsrk:45 <= to <`. That line checked two inequalities
on remaining capacity. The writer now compares a widened sum against
the loan length. Replay poisons the buffer and checks all text bytes
again after a retry with exactly the measured size.

## Synchronous listener requests

The dispatch cursor snapshots each array length while reading callback
slots live. It requests a log on exception, releases the callback and
continues with the next slot. The capability argument is built before
looking up its array. Per-surface events look up and root the array
first. Scratch Rust exposes the actual VM operations. The 32-step stock
trace now feeds the dispatch cursor. A separate K trace exercises a
throw, a hole, a later success and missing or failed event payloads.
The direct comparison does not inject VM allocation failures.

The baseline workload will query source signatures with the same
compiled fixture and hit/miss order from optimized Rust and the full
K binding. Record nine rotating Rust, repeat-control and K elapsed
times and process peak resident bytes. Include table projection and
output construction. No shipping decision follows from this sample.

## Nested wire traversal

The synchronous ABI retains six words per ancestor in a caller loan.
An option consumes depth without acquiring a root. Lists and records
save the current root and next child before any VM effect. The argument
path zips a record with its declared fields. The reply path requests
every declared field. Errors unwind in reverse order and request
index or field context for replies only. A 398-word (3,184-byte)
workspace holds the header and all 65 open containers. The visit at
depth 65 must refuse before opening another. Breadth does not increase
that workspace. All dynamic VM storage and Plan Debug rendering still
belong to Rust. Unpublished reply bytes die with the failed call.

The first focused conversion run passed 12 tests in each arm. The
new trace checks nested option/list/record entry and exit, failure
at several levels, two arguments, a failed push, the last frame and
a short loan. The raw state loan is internal to the trusted binding.
It must start zeroed and must only be resumed with a matching effect.

## Independent archive

The first provider comparison stopped with
`AssertionError: ../../host/terminal/image.lsrk`. The current image and
surface providers use TermKey and base_map_bytes. The group now vendors
both providers, the declaration sibling and snapshot 007 table support
unchanged. The remaining files come from the parent vendor directory.
The archive compares each file byte for byte with its provider.
The next run approved 946 sites, retained 420 runtime checks and passed
30 cases on all three native arms and Wasm.

During the initial session mutation sweep, replacing the mapped lookup
guard with true made a mutant repeatedly request the same operation.
I stopped its native test process and excluded this sweep. The replay now
bounds the expected effects per listener and requires a finish request.

## Listener identifiers

The host now lends flat descriptors, spans, bytes and generation
keys. K stores the bucket, VM slot and raw UTF-8 bytes after validating
the complete ID. It projects the stable retirement and survivor
partitions independently and rebases all offsets. The host can drop
the prior loans before running any array deletions. The existing
VM closure still binds the bucket, optional identifier and slot.
The host currently reserves the original text length for each
partition and truncates to K's result, so peak space can include
three copies. Each loan must fit the u32 ABI. A cumulative listener
registry above that bound still needs segmented storage.

## Installing surface natives

tui_surface_setup selects the next installation effect, capacity,
opcode and name. The host resolves the global object and reports whether
it already has tui. K chooses whether to root that object or request
creation. Setup completes only after all top-level methods are set.
The binding retains external native registration and the thread-local
context. A K trace checks both global branches, every key and capacity,
the first invalid step and short key storage. The existing Object.keys
vectors check the externally visible order.

The first property mutation run stopped before seeding with
`kmutate: the command does not pass on the unchanged copy`. The
focused replay reported `[LSR0010] mixing operator precedence classes
requires explicit parentheses`. Grouping the shift in the test
fixed it. The focused run then passed three tests per arm.

## Call and parser checks

The generated stream now also compares listener identifier acceptance,
offset, length, slot and exact bytes with the Rust UTF-8 loan. The
existing checks cover three option parsers, signatures, wire string
encoding and argument decoding. The signature and listener text checks
share input bytes. The parent mutation harness uses its own focused
provider set. For the group check the explicit frame mutations use
the current terminal provider including the imported key record.
The sample hashes include the actual focused sources and compiler pin.

## Runtime comparison

The first adapted build reported `error[E0597]: bytes does not live long
enough` at register_named_external_native. Ibex keeps the module name
as a static Rust string. The shim now checks K's bytes against that
permanent binding before registration. With this fix the live harvest
matched the stock output byte for byte. It includes a nested record in
a list with an optional UTF-8 field, schema truncation, missing fields
and bad elements. A listener deletes a later slot and appends one while
the array is running. The observed callback digits were 13, 13134,
13134. Two thrown values produced matching stack reports. Disposal
prevented a third delivery. The host checks root depth after each call.

## Sampled mutations

The final six focused samples ran in subsets with 40 changes each.
The driver checked each staged input against its sources before
writing [the sample hashes and counts](mutations.json). Of the 240
changes, 237 were rejected. The three survivors in
[mutation-survivors.tsv](mutation-survivors.tsv) select identical
integer results at zero, u32::MAX or saturation to u64::MAX.
An earlier 40-change sample on the shorter frames module had four
survivors as described in the parent table. It is superseded by the
sample on the expanded module. These samples cover a fraction of all
possible edits.

## Initial timing and memory baseline

The initial samples used the first compiled terminal contract. The first
surface commit retains that run in bench.csv. The current file records
the new storage measurement below.
The loop visits all names plus three extra keys and folds the parameter
and result IDs into a checksum. The 27 process runs returned the same
checksum. The crate and benchmark executable used opt-level 3, with
the rest of the workspace on the development profile. Laser used
release and Lean. The K measurement includes fresh table projection
and checked bindings on every lookup.

| Arm | Median ms per 200,000 | Range ms | Median peak RSS bytes |
| --- | ---: | ---: | ---: |
| Rust | 30.14 | 21.21–46.63 | 36,175,872 |
| Rust repeat | 27.32 | 22.20–46.81 | 36,175,872 |
| K with binding | 243.69 | 130.16–390.69 | 36,175,872 |

The median paired K/Rust ratio was 8.22, ranging from 2.79 to 15.60.
The repeat/Rust ratios ranged from 0.48 to 1.78. These are noisy
wall times on a shared host. Every K sample lost its pair. Peak RSS
includes contract compilation and cannot isolate lookup allocation.
The adapter currently materializes all source names and parameter IDs
even on an early hit. Borrowing those columns for a plan generation
would require the plan owner to manage their lifetime. No integrated
throughput or replacement claim follows from this workload.

## Initial verification and ownership

The group check validated 19 provider files. The final archive
approved 966 sites and kept 431 checks. All 32 cases passed on each
of O3, ASan/UBSan, Pilot and Wasm. The stock harvest matched the 251
vector assertions. Seven million generated comparisons passed. All
38 targeted faults failed a replay test. The 15 stock test names
matched the adapted 15. The default tests called 15 K exports. The
live harness covered all 16 including the mount filter and refused
all 16 per-entry bypasses. See [evidence](evidence.json).

The parent replay passed 82 cases per native arm. Running the parent's
groups.joined with the root argument set to None built the seven-group
archive and passed 78 joint probes per native arm and 78 on Wasm.
This validates the join against the parent's existing vendors. It
does not run all sibling checks. Its stale provider comparison still
needs the lead's update. No Rust files were changed in the reference.
The network feature tests were outside the offline default run.

Both rows remain partial at rung 2. See [blockers](BLOCKERS.md).
The absence of a reverse dependency was checked with locked offline
Cargo metadata. No other crate's test suite can count at this pin.

## Shared surface rows

The baseline on compiler 3214567e49 passed 32 cases per arm, 251
assertions, seven million generated comparisons, 38 seeded faults and
15 tests on both Cargo packages. The first owner draft passed the
reduced stock comparison. A control-generator error omitted the logs
argument after tuple types. Rust reported E0061 for both mapped event
functions. Matching the entire argument list fixed that error. The
first allocation test starved both the text and row arenas. A mutant
ignoring the failed text insertion could still fail the subsequent
row append. Giving one arena spare room at a time detected that fault.

The final surface session stores numeric roots, listener rows, names
and generations. A reentrant native call receives a snapshot. Retirement
selects a deletion batch with the existing partition operations and
compacts live rows and byte ranges before any VM deletion. JS arrays
stay live so an unsubscribe during the first callback affects a later
slot. The exposed callback tags select a capability, geometry or
acknowledgment projection. The same generated session type handles
call-local frames, text and log records and the pre-coercion snapshot
of a live typed array. An external callback is represented as one
channel to the host. See NOTES.md for the missing lifetime operations.

Each of the ten public entries can be switched independently to the
unchanged Rust module after a real K mount call. The control checks the
binding trace for that entry. A separate control replaces each generated
return after successful execution, and requires a changed observation or
process failure. The omitted-call check also runs for every binding.
The control binary is separate from the stock and adapted default suites.

The registry sample refused 32 of 40 edits in the initial sweep.
Two more were rejected when replayed with a two-byte ID arena and a
retire-before-install case. Six edits leave all reachable observations
unchanged. In particular stride metadata is discarded after copying
the validated bytes, so it has no independent behavioral claim. The
other six modules retain their recorded hashes and pin. The frame
sample predates the lead's terminal refresh. The refreshed providers
match the previously vendored group copies byte for byte.

## Shared wire rows

The wire owner stores each source name in TuiText and each source
descriptor in a TuiSourceSignatureRow, then projects the columns
expected by tui_signature. Branch order still comes from the Rust
Plan's source table. One schema lookup creates a fresh session. The
decoder transfers its checked projections into typed nodes and a byte
arena. An eight-word VM request is all the host retains from the walk.
K reconstructs the scalar walk scratch from TuiValueTraversalRow and
TuiRootFrameRow, calls the same tested transition function, saves
the next child and releases finished frames. Both property directions
use the published callback request. Reply bytes remain in K until a
successful finish. An exception discards the session.

The argument mismatch path now decodes the original bytes with Plan's
K reader, locates the node by the same breadth-first ordering as
tui_args and renders it with the unchanged Plan Debug formatter.
The host supplies the exception value string from Ibex. K emits
parse errors, type names, paths, arity and diagnostic text. The
generator compares the K diagnostic with Rust for every argument input.
The default call-site probes still compare the actual VM observations.

The first standalone link failed on duplicate laser_base_validate.
After making the formatter helpers local, the combined link exposed
a second duplicate, laser_tui_text_create. The driver now checks that
each native owner exports only the generated host methods and that
the formatter exports only laser_tui_wire_message. The linked VM
observations then matched all the committed vectors and live traces.
This check depends on nm and objcopy on the current host.

The transport sample initially refused 35 of 40 edits. A separate
test with two-byte text and output arenas exercises exhaustion,
rollback, empty strings at the end of a loan and repeated loading.
It rejects all five remaining changes, trying each location where
the edited token occurs more than once. Two of three surviving
message edits failed with a one-byte queue and destination. The
last change visits a guaranteed empty child span for scalar values.
The initial report failed because two dependencies have the basename
text.lsrk. The formatter report now verifies the exact concatenated
input, which includes both files, against the source bytes. The
conversion sweep refused all 40 mutations on the private walk helper
and its companion functions. All sample hashes include the original
pin and test input. The six old samples were preserved until the
conversion source changed.

## Signature benchmark after the storage change

The nine rotating triplets in [bench.csv](bench.csv) returned identical
checksums for 200,000 source queries per process. Conditions follow
the initial measurement. The lookup now includes a generated owner,
text and signature storage, column projection and lookup.

| Arm | Median ms | Range ms | Median peak RSS bytes |
| --- | ---: | ---: | ---: |
| Rust | 31.79 | 20.58–80.67 | 36,175,872 |
| Rust repeat | 56.39 | 30.89–94.70 | 36,175,872 |
| K with binding | 402.48 | 188.58–663.71 | 36,175,872 |

The median paired K/Rust ratio was 11.44, ranging from 5.73 to
17.64. The repeat/Rust ratio was 1.66, ranging from 0.62 to 2.98.
The host was busy and the baseline varied substantially. Every K
sample lost its pair. The host still needs a stable Plan generation
handle to amortize table construction.

## Integrated call controls

The independent runtime check reached 40 generated bindings. Discarding
the result of each binding after a successful return changed an answer
or caused a failure. The ten public-entry substitutions invoke K and
then enter the stock Rust module. The control checks the expected
binding set for that specific entry. Another pass poisons results only
within the selected entry, so calls made through other paths cannot
hide an unused answer. No extra module enters the adapted default test
binary.

One full run stopped during substituted-return tracing with
`FileNotFoundError` on `calls/substituted`. No marker was present in
that probe directory. The cause was not established. Replaying all
40 substitutions on that same executable succeeded. The driver now
reports the binding, process status, stderr and observed calls if
a marker is missing. The run without a marker gets no credit.

## Audit follow-up on compiler 3214567e

The review reproduced the three native arms and Wasm on Darwin after
changing archive handling. It exhausted disk at Cargo link time. The
first local attempt to keep selected symbols on a cross-compiled
arm64 object reproduced LLVM 18's unsupported Mach-O option. Renaming
the non-ABI functions worked. The check now runs this cross probe
when the required tools are present. The native Darwin application
was not available on the lane. All 26 provider files matched. The
Plan Debug table matched the generator built with the pinned Rust.

The focused frames hash differed from the committed one. Reconstructing
the exact joined bytes reproduced the other eight digests. The lane
changed frames, args and messages, and ran their three sweeps with
the focused native tests first. No sampled change in those files
survived. The original implementation and tests of the other six
modules were unchanged. Their historical results retain their pin.
An intermediate full run stopped before injecting one args mutation
because the new reader had introduced a second matching condition.
The original site is unique again in both the group and lead drivers.
The group also tests four more faults in the new paths.

A read-only mapping separated length from physical allocation cost.
The old wrapper returned Ok(0) on 4,294,967,295 bytes and OverflowTrap
on both 4,294,967,296 and 4,294,967,297 bytes. Stock Rust read the
initial nine bytes in all cases. The original adapted binary panicked
on unwrap. K now consumes a single field in a bounded window, retaining
depth and outstanding sibling counts in a fixed state array. Host
offsets advance by the actual field size. This also handles counts near
a page boundary because the view starts at the tag. A million comparisons
reconstruct the breadth-first columns from this preorder traversal.
They check refusal codes, positions and arguments as well as payloads.
The live probes cover duplicates and late differences in long keys,
more than one page of parameter IDs, nested reply strings, UTF-8 crossing
a page, wide mismatch diagnostics and the retained generation table.

This changes the storage claims above. With wide arguments the host
keeps the node index, offsets and subtree links. For large schemas it
orders row and parameter loans. For wide diagnostics it assembles K
fragments, including the host-width arity when it exceeds one word.
Reply pages drain from the K owner into a private result Vec. The
adapter releases that Vec on failure. Frame and listener data are
grouped by the adapter, with rows and payload per page in K. The
comparison observes logical rows and ID bytes, without counting ID
continuations as another registration. The VM owns the actual slots.
The experiment does not bound allocator high-water memory or model
an out-of-memory abort.

### Current signature benchmark

The [raw samples](bench.csv) contain nine rotating triplets. All
checksums agree for 200,000 calls per sample. The median paired
K/Rust ratio was 7.10 with a range of 3.62 to 10.21. The Rust
repeat ratio was 0.89 with a range of 0.54 to 1.60. All three
arms reached a median peak RSS of 36,175,872 bytes.

| Arm | Median ms | Range ms |
| --- | ---: | ---: |
| Rust | 29.66 | 20.20–51.11 |
| Rust repeat | 24.20 | 20.33–45.05 |
| K with binding | 195.02 | 170.42–339.59 |

These measurements include the bounded signature table build. The
repeated Rust timings vary widely under fleet load. They do not
establish an improvement over the previous run.
