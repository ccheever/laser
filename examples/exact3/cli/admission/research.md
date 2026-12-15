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
