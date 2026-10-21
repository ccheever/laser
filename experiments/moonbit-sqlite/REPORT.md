# What the MoonBit SQLite experiment teaches Fire

**Status:** Preliminary observations from one development episode, 2026-10-21.
No Fire semantics or feature has been ratified by this experiment.

The durable research synthesis is in
[LLP 0003.006](../../llp/0003.006-moonbit.research.md#hands-on-sqlite-reader-experiment--2026-10-21),
including final measurements, lessons for Fire's four goals, and open questions.

The implementation and analysis are complete for the stated bounded scope.
Independent static-review provenance and dispositions are in
[review status](evidence/REVIEW-STATUS.md). A slow Grok review remains asynchronous
and is not counted as received evidence unless that record is updated.

## Outcome

[observed] We built a MoonBit SQLite snapshot reader and a TypeScript consumer.
It reads schema metadata and physical records, including interior table B-trees,
overflow payloads, exact signed 64-bit integers, Unicode text, and blobs. The
same core executes as JavaScript, Wasm-GC, and native code. The browser demo
opens a local file; a Node CLI uses either JS or Wasm. Full contract and exclusions
are in [README](README.md).

[observed] The independent oracle is Python's SQLite, with fixtures generated
from SQL and compared after the explicitly documented physical-rowid normalization.
The initial integrated run passed 23 fixtures (8 valid, 9 malformed, 6 unsupported),
plus 3 focused tests on each MoonBit target. Node and Chrome adapters each matched
all fixtures on JS and Wasm. Seeded mutation probes returned structured results
without uncaught traps; this establishes bounded exercised behavior, not complete
format validation or reliability on arbitrary input.

## Development experience

[observed] The [diary](DIARY.md) records the actual sequence, including errors.
Two Sol implementation lanes worked concurrently: the reader and an independently
constructed SQLite oracle. The orchestrating agent wrote the TypeScript adapter,
integration harness, and this analysis. No controlled comparison against another
language/model was performed, so we cannot conclude that MoonBit improves agent
success rates, tokens, or development wall time relative to Rust/TypeScript.

[observed] The first core implementation checked and then matched most fixtures
quickly. Repairs included consulting the installed API to construct immutable
Bytes via an array, adding syntax parentheses, and using the current package
configuration. The tool migrated old JSON configuration with moon fmt. Core
source tests then ran on all three targets without rewriting the parser.

[observed] Independent validation caught mistakes in the experiment itself:
blob protocol field spelling and a false astral-Unicode fixture claim. The host
test generator also used the wrong test-import scope and tried to construct a
read-only JSON variant. Its first enormous literal diagnostics overflowed the capture
buffer. Reworking the generator exposed a UTF-16 surrogate-splitting error in
JavaScript; chunking by Unicode scalar values fixed the generated source.
These were author/harness mistakes, not demonstrated compiler defects.

[observed] Independent static review found and prompted correction of a host
validation bug: an error-code array could pass a String() membership check and
escape with an incorrect declared TypeScript type. The adapter now requires a
string and tests that counterexample. The actual generated declarations and their
helper are also compiled with the consumer, rather than suppressing the import.
Review requested executable evidence for malformed-input oracle claims. Retained
probes now show eight integrity-check failures; SQLite accepts the invalid-UTF-8
storage bytes, while Python's text decoder and our strict reader reject them.
That last case is a reader policy boundary, not SQLite format corruption.

[observed] The reference queries on overflow-cycle and bad-cell-offset returned
rows even though integrity_check reported corruption. [inferred] An oracle must
match the property being claimed: equal query results are insufficient evidence
of storage-format integrity. Strict Unicode convenience types can also narrow a
database value domain unless a raw representation is available.

[inferred] Version-matched examples, discoverable core interfaces, and actionable
diagnostics helped more here than claims about an AI-native language. Fire should
make checked package/FFI examples easy to obtain through its normal tool interface.
Diagnostic size should remain bounded even for generated code containing huge
literals; printing an entire line can obscure the useful repair information.

## Compilation and execution

[observed] Measurements, exact commands, sample arrays, versions, and artifact
hashes are retained in [the recorded results](evidence/results.json). Build
measurements include command startup. A clean-package build retains the installed
SDK and its bundled core and does not flush OS caches. Runtime measurements use
one warmed process, five warmups, and 25 samples of the dense fixture; the core
also serializes the complete result to JSON.

[observed] In [the initial integrated run](evidence/initial-results.json), the uncompressed core JS module was 121,894
bytes, and Wasm-GC module 36,989 bytes. These exclude the TypeScript adapter,
demo, host engine, and Wasm-GC collector. They are not standalone binary sizes.
The 208,896-byte dense fixture had median end-to-end latency about 7.20 ms on JS
and 10.38 ms on Wasm, including host decoding/validation and, on Wasm, input hex
encoding. With preencoded input and no host JSON parsing/validation, the measured
core calls were about 4.81 ms JS and 3.86 ms Wasm; the Wasm call still decodes hex.
These are different boundary costs and must not be presented as a pure backend
speed comparison. Build and runtime results from subsequent revisions are retained
in the final results file rather than silently replacing this initial observation.

[observed] A second full run after exercising the bootstrap script also passed.
With SDK/core already bundled, cleaning this package and building release JS took
154.8 ms; the Wasm-GC build took 191.2 ms. A no-op JS build took 25.7 ms and a
diagnostic wording edit took 135.1 ms. These are single observations on this Mac,
not latency distributions or cold-machine measurements.

[observed] The final retained run, after the review-driven host/harness repairs,
passed the complete verification again. Clean-package release builds took
118.1 ms JS and 113.7 ms Wasm-GC; a no-op JS build took 18.9 ms and a diagnostic
wording edit took 100.2 ms. Dense-fixture medians were 9.44 ms JS and 13.00 ms
Wasm through the adapters, versus 5.87 ms and 4.92 ms for the respective core
calls with the inclusions above. Core artifact hashes matched the initial run.
The initial and final JSON files are retained; the intermediate second run's
figures above are a diary observation, not a separately retained results file.

[inferred] Fast local iteration is promising: the initial no-op release build
was about 16 ms and a diagnostic-only source edit rebuilt in about 92 ms. This
small module offers no evidence about large codebases, dependency invalidation,
cache scalability, or costly optimized workloads. We measured neither native
throughput nor a matched C/Rust/SQLite performance baseline, peak memory, allocation
counts, browser performance distributions, or total CPU. Maximum performance
claims would be unsupported.

## What changes in our thinking about Fire

| Goal | Observation | Proposed lesson and limit |
|---|---|---|
| Agent native | The reader and oracle were easy to express, but API and test-generator assumptions caused several repairs | [inferred] Invest in exact interface queries and executable examples. We did not measure an agent-efficiency advantage. |
| High performance ceiling | Binary offsets and exact integers were expressible; data copies, JSON, and hex dominate parts of the boundary | [inferred] Make data representation and transfer cost inspectable. This prototype does not test explicit allocation control or a performance ceiling. |
| Fast, efficient compilation | Subsecond local checks/builds/tests on a small package were observed | [inferred] Preserve a cheap local loop before building distributed caches. Measure total work and scale separately. |
| Build exact2, snapback4, and Exposé | One portable data module worked through native tests and browser/TypeScript adapters | [inferred] Useful boundary evidence, but no product integration, callbacks, async lifetime, resource cleanup, OS services, or migration was exercised. |

[inferred] Keep SQLite's storage values separate from convenient application
types. Exact integers, non-finite floats, invalid text, rowid aliases, and defaults
need explicit contracts. A generated TypeScript type alone cannot settle them.

[inferred] Multiple targets are practical, but selecting a target is insufficient
to produce a good boundary. A JSON/hex bridge can establish correctness cheaply
while hiding costs that matter in a real application. Fire should expose and
measure those costs before calling an adapter seamless.

[inferred] MoonBit is credible enough that Fire's differentiation should be
demonstrated through a stronger complete workflow or systems capability, rather
than a checklist of the same backends, tests, and compiler features.

## Next discriminating experiment

[inferred] Improve the Wasm binary boundary while holding the parser and fixtures
fixed, then add a caller that retains state and makes incremental reads. Measure
copy/encoding cost, retained memory, cleanup, and independently graded agent
changes. A matched competent Rust or C implementation would then help test the
performance claim. A SQL engine or writable database would add much more domain
work before answering those particular language questions.
