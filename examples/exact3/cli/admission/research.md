# CLI admission and formatting study

## Formatter boundary

[observed] The merged Contract CLI has no K format_source_at or
span_byte_range. The former remains the external Rust call, including
its source loading. The latter has a local K stand-in, xcli_a_span,
in fmt.lsrk. Reuse Contract's version when it lands. The span starts
and ends are one-based byte columns. The diagnostic reader computes
the displayed column after clamping them to UTF-8 boundaries.

[observed] On 1,000,000 deterministic source, path and coordinate
combinations the K range agreed with the two Rust functions. The path
matcher from fix preserves an initial relative dot and parent components.
There were 268,055 present and 731,945 absent ranges. All 96 command
comparisons agreed on the complete result, text, findings, next steps,
artifacts and final file contents. They check mode 0640 and directory
contents after each real run. This includes the table's example, the
missing file, non-ASCII inputs, CRLF and all eight flag combinations.
The 119 replays include 13 synthetic write sequences. They cover a short
write, interruption, zero progress, a failure in each fallible phase,
cleanup failure after the first error, the last available name and all
1,000 collisions. Wasm checked 9,097 calls including short destinations.
The [24 automatic faults](oracle/atomic-mutations.tsv) in the atomic
writer all failed the Wasm replay, with no timeouts.

## Cost of a real command

[observed] The [samples](oracle/bench.json) alternate optimized Rust,
K and a second invocation of Rust in forward and reverse order. Each
program uses the same Contract library, arguments, source file and
postconditions. It times the handler from the first target choice through
the complete result. Restoring the fixture and checking the result are
outside the clock. Each row has 15 paired samples, median times and
paired changes with a 95% interval from 10,000 bootstrap samples. Peak
RSS is the maximum across child processes.

| Work | Rust / K ms | Paired change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 128 checks | 93.784 / 59.647 | −22.78 [−47.39, +15.12] | −22.92 [−58.71, −9.44] | 4,407,296 / 4,407,296 / 4,407,296 |
| 8 replacements | 209.841 / 211.308 | +3.96 [−19.28, +46.56] | +12.08 [−16.61, +101.67] | 3,997,696 / 4,046,848 / 4,014,080 |

[inferred] The first Rust check took over two seconds. The repeated
Rust control was as far ahead as the K arm across the paired samples.
Neither result establishes parity. Preserve fsync, link semantics and
the original read-only mode when revisiting performance. An integrated
profile should separate file latency from the cost of copying a large
formatted string into both JSON and text.

## Language considerations

[inferred] Explicit phases keep an I/O failure stable through cleanup
and let the test driver inject short writes without a second policy
implementation. A separate tag for the location policy would make the
nine argument words easier to audit. Shared value records work inside
K. This boundary still has to cross the generated host ABI. No new
language feature is necessary for this slice. The lane brief excludes
external reviewers. The design panel seats remain open.

## Input from editors

[observed] The stock and adapted check handler agreed on 17 requests
including malformed flag combinations and the two grammar outputs.
The comparison hashes the serialized result, text, findings, next steps
and artifacts together. The remaining 109 cases compare warning and
error names, bounded reads, UTF-8 errors, five large read sizes and
54 buffer sets, including duplicate paths through a symlink. The
three-arm suite has 156 editor cases. The two suites together reach
9,775 Wasm calls. All 24 seeded editor changes were refused.

[observed] The generated comparison agreed on one million typed buffer
decodes and path checks, with 560,891 accepted sets and 500,345 paths
with the required extension. Keeping the path relative until the
extension check matters for empty names and dot components. A serde
struct may be a sequence with fields in declaration order. The K
decoder accepts these in addition to explicit keys. Rust still formats
errors for rejected input. Producing exact diagnostics for malformed
JSON and all rejected shapes remains open.

[observed] The first adapter installation replaced an expression inside
its own newly added input function. Rust reported E0425 for check::run.
Matching the original multiline target binding fixed the splice. A fresh
stock and adapter run reproduced all 126 saved answers. Cargo emitted
build dependencies after the release versions of serde and exact_schema.
The harness selects the optimized artifacts to keep the ABI consistent.

## Host guidance and range ordering

[observed] All 308 [stock answers](oracle/sites.jsonl) agreed with the
adapter. The four full calls use the source literals from the authored
binding and conditional drawing tests. They compare the full result,
text, findings, next steps and artifacts. The other 304 cases include
all 32 list hints and four CLI overrides, supplied and empty host
guidance, a root drawing with and without explicit sites, the full
unsigned count range, related sites, emoji, equal file prefixes and
ties in byte position. The three K builds agreed on all 304. The
[comparison](site-comparison.json) records the 24 seeded faults and
the aggregate Wasm count. No Rust test file is covered by these four
calls alone.

[observed] An initial scratch link overlapped a Cargo rebuild and lacked
the exact_js_ts_build rlib. The next stock run caught an undeclared
overlays-stdin flag in the synthetic request. Filling the same flag and
argument slots as the parser made the stock handlers run. A short
style key then produced BoundsTrap in the adapter. A prefix probe with
eq_at requires enough bytes, including after the decimal digits.
The first list hint buffer also rejected a valid 296-byte hint. It now
has room for 512 bytes, checked against the complete provider list.

[inferred] The explicit range loan makes publication easy to audit,
but the current adapter copies each earlier range on each duplicate
probe. A packed table for the whole admission result and a single pass
would reduce allocation. The sort uses an in-place heap of ordinals.
It orders by display path before offsets. Equal offsets within a file
derive the same source location. Investigate the cost of copying files
and sorting separately before drawing a conclusion about speed.
