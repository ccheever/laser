# Apple product builds

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] LLP 0041 §What the ports taught us and LLP 0041.004 §Conversions
motivate comparing written bytes and counts separately and retaining u32
indices. LLP 0037 §Results and decisions motivates an exact-capacity case
and a short output with its earlier contents intact. The directory and
layout graph examples reserve before publishing. This path needs one
exclusive contiguous window, with no persistent graph.

## Measurement plan

Compare product_directory on the two origin fixture names, an ordinary
private product and a shared product among Unicode separators. Use the
original function compiled by rustc -O and generated K bindings with
the same synthetic root, process environment, owned OS result and checks.
Also compare pure shared-name selection with Rust split_whitespace.
Alternate order across eleven pairs. Report median paired K/Rust and
a resampled 95% interval, a Rust/Rust control and peak process RSS.
Keep Rust unless every workload has a clear win and integration passes.
This measures path construction and its boundary. Full SDK link timing
is a separate workload.

[observed] The first run in benchmark.json puts selection at 2.57 times
Rust (paired interval 2.49 to 2.71), the directory boundary at 1.45
(1.43 to 1.55). K decodes every scalar even after an early match because
an invalid suffix invalidates the whole environment variable. The isolated
Rust comparator takes a validated string. This favors Rust in that arm.
The directory arm includes environment acquisition on both sides.
Retain Rust. No language change proposed. The base 007 text provider
supplies UTF-8 decoding and Unicode whitespace without a local character table.

## Entry dispatch

[observed] The original products module ran unchanged against observable
build_at and stamp callees in oracle/entries.rs. The 70 rows include
provider errors, empty successes and all action tags. The other 110
rows link the unmodified tool directly. Three private cases check invalid
action and UTF-8 inputs. Both bounded surveys refused 40 faults each.
The dispatch trial does not time child providers. The ABI keeps payload
loans live with the caller. The matching Rust enum is decoded only at
the edge. K tests the action, optional arguments and success policy.

[inferred] Passing a request value for an immediate child call avoids
storing a callback in K. This uses the same pattern as the other group
handoffs. No new syntax is needed for this boundary. A scalar tag cannot
prove the lifetime of a foreign payload. Keep the adapter experimental.

## Build choices and product identity

[observed] oracle/jobs.py takes the target, archive, fixture flags, names,
identifier and preparation expressions directly from build.rs into a
scratch Rust driver. The 1,290 answers cover 384 target combinations, 256
archive decisions, 560 fixture rows, 84 pairs of names and identifiers,
and six preparation observations. Probe names come from the startup
and edit fixtures. This compares the input projection only. It gives no
evidence for rendering the UI, staging the probe source or committing edits.
The carrier probe records success order. Local tests cover prior failure,
misuse, malformed text and the no-write guarantee for short windows.
The policy truth tables are local tests, weaker than differential rows.

[observed] The first matched integration sample in integration.json
contains 29 passing tool library tests and four passing dependent tests
in each arm. The origin suite had nine passes, one failure and two ignored
in each. The after-call trace includes 28 build decisions and four dependent
directory calls. An initial dependent filter selected zero tests and the
driver rejected that result. The correct path is resident_tests::caltrain::.
The SDK fixture compiler accepted the normal and seeded Swift sources.
Neither compile executed a simulator.

[inferred] Scratch Rust retains the manifest, plan and provider payloads.
The observed tests stop mostly at admission. No integration or timing
claim for a signed product follows from these results.

## Input acquisition and session setup

[observed] The five input operations in inputs.lsrk keep the parent
and manifest slots private until all reads succeed. The first bounded
survey accepted five of forty mutations. Three modified a redundant
upper bound or read the same absent slot. Two removed guards on corrupted
pending operations. Dropping the redundant choices and testing those
protocol errors brought the next survey to 40 refusals in 40 trials.
The first release trace also compares an error arriving with cancellation.
The first provider failure wins. A completion which acquires a value
during cancellation must release it. Charging stops before cleanup.
The Rust API itself has no continuation or cancellation parameter.
These traces test the K protocol and cannot establish Rust equivalence
for that extension.

[observed] The first entry harness used integer match arms. K rejected
this form before running the tests.
Explicit equality conditions preserve all action tags. The compiler's
existing scalar and slice parameters suffice for consecutive requests.
No language change proposed. The dispatch size and lifetime limits
belong to the binding and remaining port work.

[observed] Session assembly covers 64 constructor cases, 32 declaration
cases after an optional dialog rewrite and 36 worker cases. The captured
clock and image prefixes are local literals from swift_link.rs, checked
against the two methods in the original file. Reuse the link group's
versions when available. The worker fixture substitutes a single set
bit for each provider exclusion, retaining the Boolean conjunction and
final selected-input condition from the Rust code. The adapter materializes
the pure selector answers before the K call. Rust short-circuits some
of those reads, so this can add work. There is no timing evidence for
the worker path or for a complete build.

[observed] The portable group uses seven implementation files and one
unchanged base 007 text module. A smaller trial join of just canvas,
world and products through the lead's combined graph failed with
`[LSR0102] unknown K function num_scale10` and other numeric dependencies.
The full declared order includes those providers. In the runtime join
the world sources through target.lsrk supply the contact checker, and
the canvas number writer, UTF-8 validator, size helper and plan module
supply the admission checker. Rust supplies the manifest JSON and plan
projection. The world provider receives a borrowed sorted list of
surface names. No world or canvas source belongs to this group's count.

[observed] The canvas adapter first resolved Result to the Apple tool's
single-parameter alias, triggering E0107 and E0308. The generated overlay
now qualifies std::result::Result. The original Rust module stays intact.
The first harness link also tried a nonexistent debug/deps directory.
The current harness discovers dependency directories from Cargo's
compiler-artifact stream.

## Measurements and disposition

[observed] benchmark-final.json contains eleven new pairs per workload,
80,000 calls per process. The median ratio for selection was 2.67
(bootstrap interval 2.38 to 2.84). For the full directory call it was
1.43 (1.36 to 1.49). Rust/Rust medians were 1.00 and 1.17. Median
process peak RSS was 2,686,976 bytes for Rust selection and 2,588,672
for K. Directory RSS was 2,883,584 for Rust and 2,801,664 for K.
These include startup, allocator and loader costs. The benchmark reserves
one output window sized for the longest candidate. The real adapter first
measures, then writes. The harness checks an aggregate of lengths for
timing and the separate vector replay compares bytes. The real directory
function calls root only when necessary. The benchmark replaces root
with a fixed path. No integrated speedup or memory win is established.

[inferred] Keep the experiment isolated. If profiling later shows this
path matters, test a byte scan for ASCII tokens that still validates
invalid suffixes and uses the Unicode provider on non-ASCII. Measure
under the same ownership and failure contract before considering a switch.
The findings do not justify changing K syntax. No sub-RFC is proposed.

Astra 6.3, Fable and Neon seats are open. The products brief excludes
reviewers, other agents and remote commands. This is the author's
assessment only. No independent-review rung is claimed.

## Reproducing the joins

The group command starts from ../PLAN.md and the local order file.
The runtime provider set is constructed in oracle/adapter/providers.py.
For the extra whole-tool graph in joined.json, use the lead's Python
module from the apple/tool directory with AT_WORK set to an existing
scratch directory and RUST_TREE set to the pin.

```python
import sys
sys.path.insert(0, "oracle")
import combined
groups = [row["group"] for row in combined.manifest()
          if list(combined.sources(row["group"]))]
print(combined.build(groups))
```

[observed] At the second local integration merge no new prerequisite
implementation arrived. The complete writer order built 508 source files
with 16,803 approvals and 9,580 residual checks. This is a compilation
observation only. The group includes no copies of unlanded provider
implementations. In the standalone workload K builds with just its
ordered K files. It needs neither Rust source nor generated Rust data.

## Pin and fixture diagnosis

[observed] A separate scratch Rust driver included the unmodified
fixtures.rs with the workspace root fixed to the pin and errors converted
to strings. Calling source independently kept the first error from
hiding later ones. Fourteen of fifteen CASES, all four edit SEEDS and
background-edit returned Swift text. Only lost-wake-without-deadline
failed. This check exercised neither stage nor a device.

[observed] A late exception in the evidence writer reported
`NameError: name 'session_raw' is not defined`. That variable belonged to
the harvest function. Count rows in the verified session.tsv after the
harvest instead. The third local merge had no new prerequisites.
The lane environment selects 3214567e, the compiler in update 7. The
heading of COMPILER.md still names dc92ac9b. Evidence records the
environment pin.

## Paths and output choices

[observed] The first adapter canonicalized the workspace on private
products. The reference can skip that call. The K request now checks
the shared names once and asks for the root only when needed. In the
adapter control the root function panics when forbidden. All 110 raw
paths matched, including 57 with that guard enabled. The private path
may contain non-UTF-8 bytes. A second pass through the original dispatch
module and the adapter checks 71 results and removes each of 11 K calls
in turn to verify that the trace detects the bypass.

[observed] Another 24 Rust projections compare Compile, Link and
OriginLinkSeed under every combination of resident, simulator and
reference. The harness records directory calls separately from the
final path. OriginLinkSeed can replace a path after a directory request.
The Swift cache can still use the compile matrix with a resident output.
The K selector supplies these decisions and the SDK and manifest flags.
Rust holds the resulting PathBuf and deployment target loans. These
vectors add no evidence for the publication, SDK or link operations.

[observed] benchmark-adapter.json repeats the eleven pairs with the
directory implementation extracted from the updated adapter. The K
variant now includes the root decision, exact allocation and second
call to write the bytes. Both sides still use a fixed workspace root.
For 80,000 calls the median Rust and K process timings were 30.90 and
45.63 ms, with a median paired ratio of 1.48 and 95% interval 1.13
to 2.00. Median peak RSS was 2,850,816 and 2,768,896 bytes respectively.
Selection measured 5.95 and 15.51 ms, ratio 2.54 (2.47 to 2.65),
with RSS 2,670,592 and 2,588,672 bytes. Rust/Rust control medians were
0.96 and 1.00. The comparison does not qualify either path for adoption.

[observed] Final evidence.json records 521 passing checks per arm,
1,626 observations, 280 refused bounded mutations and 18 independently
seeded source changes caught by tests. The final combined build added
one Lean approval to the earlier count, for 16,804 approved and 9,580
residual. The integrated suites exercised three root decisions, six
directory calls including the two-pass writes, 28 world checks and four
canvas plan checks. They did not reach the output selector. The adapter
control replayed directory bytes separately. The five Rust test files
in the overlay were identical to the pin. See REPORT.md for the failing
stock fixture, ignored cases and gate timeouts.
