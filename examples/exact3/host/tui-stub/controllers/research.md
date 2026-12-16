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
The original admission tests compared error classes. At that stage
Rust formatted and prefixed conversion errors. The linked probe also checks transient
root balance after a missing record field and an invalid list item.
K supplies every reply extent with the Plan writer in an internal
arena, including the header for each nested value. The first adapter traversed the
VM, performed coercions, maintained roots and accumulated the extents.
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

## Limits of the initial replay

All provider files are unchanged. No replacement VM, collector or
terminal store was synthesized. JS effects, host memory lifetime and
the aggregate traversal remained with the first Rust adapter. Fault injection
does not exhaust VM allocations or prove behavior under arbitrary
reentrancy. The later live tests below cover the two replacement modules.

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

## Listener lifecycle on compiler update 7

The stock VM script in oracle/live.rs delivered 111 and then 1111234.
It reused a pre-existing global object, removed a listener twice,
registered another listener during delivery and captured two throws.
Releasing generation 0xffff_ffff_0000_0002 stopped delivery. The host
keeps root handles and calls the VM. The K event cursor selects cleanup,
the next borrowed item, the entry length and the request to report a
throw. Capturing length once defers new registrations until the next
delivery. The first mutation run missed a write to the unused batch
cursor after a capabilities notification. A direct cleanup test now
checks that the cursor stays at zero.

## Setup, typed data and native commands

The API installation loop requests the two map objects, the listener
array, shared function handles and the optional global allocation. A
typed or raw VM buffer remains borrowed until K finishes copying it.
The host supplies the original capabilities and terminal store, performs
heap reads and writes, and holds opaque roots. All 19 surface and wire
exports changed the trace or the process outcome when skipped and when
a returned value was replaced. The byte trace agreed with the 148,930
bytes observed in stock. All 160 sampled mutations were refused after
the cursor test. Rustfmt required a space after the open range pattern
in the setup adapter.

## Wire traversal and measurement plan

Compare the same Plan-guided list decode and re-encode on the original
VM and the K adapter. Also time one resize callback per dispatch on a
registered surface. Prebuild the schema, VM and inputs, then measure
2,000 operations of each workload separately in a fresh process. Rotate
stock, repeat stock and K over nine samples. Check each checksum and
record peak RSS including initialization. Use the medians for the ratio
and the paired range for spread. The test includes VM overhead and ABI
crossings. Neither result alone isolates K execution cost.

The private formatting helpers in exact-num are joined in dependency
order from the unchanged port. ShortestDebug uses mode 4. The Plan
value formatter follows decoded columns without reconstructing the
Rust enum. Error paths include the original name and array index.
The notes replay initially returned LSR0102 for gr_HEX because the
codec refers to the table in grants/sha256. Adding that unchanged
sibling to the focused build resolved it. A first traversal mutation
exposed a missing unwind check. All 40 traversal and 40 error-message
faults were refused after extending the failed completion traces.


## Retention and failure probes

The first listener test kept the bucket in a Rust string. The K
registration command now publishes the UTF-8 bytes and a separate
presence bit. An empty string still identifies a specific surface.
After removing a generation with both kinds of listener, the retained
callback from the next generation runs exactly once. Stock and adapted
counts at the three observation points were 111, 211 and 211.

The initial registration run reported three survivors at
`if slot==0xffffffff: return false`. Equal input and destination lengths
had always left sufficient arena credit. A one-byte arena now has to
refuse a two-byte name with no output change, followed by a successful
two-byte retry. The initial Debug sample also missed the short
destination boundary and invalid text or child ranges. Exact-fit and
one-byte-short writes and invalid offsets now distinguish these cases.
The eight final ledgers contain 320 refusals without a timeout. The
private projects were compared byte for byte with their K inputs,
including all imported siblings, before recording the hashes.

The linked example matched the 148,930-byte harvest plus the assertions
on callback throws, reentry, held roots and diagnostic strings. A scratch
control initially ran the prior executable and reached only 23 exports.
Running the freshly linked executable reached all 24. Both skipping an
export and discarding its result changed the answers or the exit status
for every one. The root check derives its control list from the source.

## Resize delivery and wire round trips

The 2,000-call trial was sensitive to scheduling. For wire conversion
the repeated Rust median was 31% higher than the first. The recorded
samples therefore use 20,000 calls per process. A resize calls one
listener. Each round trip decodes an eight-number list and compares
the re-encoded bytes. The harness also checks the VM root count on
every iteration. The package and example use optimization level 3.
Other crates retain Cargo's development settings. Both arms use the same
VM, allocator and terminal dependencies. See bench.csv for all samples.

The first 20,000-operation trial ran the measurement function in a
separate scratch project. Median K times were 1.81 times Rust for
resize and 1.55 times Rust for wire. That run reported 18,087,936
bytes per child. The table below reports the subsequent end-to-end
`./check.sh surface-bench` run. Both series agreed on all answers.
The two stock runs also varied, especially on the wire workload.
Input checksums were 20,000 for resize and 31,360,000 for wire.

Surface used nine triples of 20,000 operations. Each child started a
fresh VM. All checksums and retained root counts agreed. Times are
medians in milliseconds. Each range compares paired samples against
the first Rust run. RSS is median peak bytes in the same arm order.

| Workload | Rust | Rust repeat | K | K/Rust medians | K/Rust range | Repeat/Rust range | Peak RSS |
| --- | ---: | ---: | ---: | ---: | --- | --- | --- |
| resize | 26.527 | 29.013 | 46.039 | 1.74 | 0.83 to 5.65 | 0.49 to 2.20 | 22,806,528 / 22,806,528 / 22,806,528 |
| wire | 127.816 | 172.043 | 165.002 | 1.29 | 0.30 to 2.02 | 0.73 to 1.57 | 22,806,528 / 22,806,528 / 22,806,528 |

The measurements include VM work and API crossings. Shared-host
scheduling produced wide ranges even between Rust runs. Treat the
higher K medians as observations on this host. Process RSS includes
initialization and cannot isolate per-call allocation. Raw samples are
in bench.csv.
