# Directional analysis and CSS line breaks

## What changed ownership

The first slice replayed only the visual cursor. That was sufficient to
test a seek, yet it left paragraph construction and orchestration in Rust.
The current native adapter creates one K job per operation. It can drop
a suspended job without publishing intermediate rows. A new session
starts with a fresh slot. Rust lends immutable input on each poll, drives
the executor, invokes the external Shaper and copies finished results into
the types the original callers use. Binding creation, input registration
and result conversion add work outside the K scheduling budget.

Direction stores the explicit status stack, first-strong links, active
indices, level runs, isolate mates, sequence rows, paragraph columns and
visual scratch. Sequence collection follows the mate in TeIsolateLink and
reads TeLevelRow directly. Scatter adds the implicit increment to the
explicit level and publishes through te_level_resolve. TeSchedule retains
credit through each suspension. Empty levels in a compact paragraph mean
use the base. Missing cells in a nonempty paragraph cause a refusal where
stock indexing panics. The pure LTR shortcut must precede the base check.
The distinction between an absent base and a supplied 255 matters.

CSS uses the shared flow slots, source and style columns, two break
histories, projections and checkpoints. It asks for words by language
run and generation. It can resume restoration partway through a reply.
K exports visible scalars, maps offsets and publishes the breaks. Rust
lends the resulting UTF-8 to the grapheme and provider APIs and retains
the external provider and version strings. The host's overflow setting
governs the panic for an overflowing provider offset. The parent supplies
Unicode data, core work, grapheme and line break helpers, the wrapping
predicate and the seven shared interfaces. No new external dependency or
floating-point implementation was needed.

## What the tests missed

The original visual examples never put a non-space cell precisely at the
trailing-place threshold. Looking only at visual order would still miss
the error. The distinguishing output is the two spaces' levels. The
embedding example must reach 125, overflow an isolate, insert another
embedding and then leave the isolate. The extra embedding changes what
the following PDF pops. A cut at ASCII 33 also survived portable replay
although a browser test failed. The new boundary records and controls
are listed in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The first owner probes exercised successful publication more thoroughly
than refusal. Sampling found out-of-phase calls, repeated initialization,
a short destination and an exact-lookup case. On a sealed projection a
lower-bound fallback can accidentally find the right answer. A direct
text job with no projection distinguishes the cases. A failed second
order store under a four-byte budget now tests poisoning. A bounded
one-step sequence test separates phases without needing to wait for a
mutant to hang. The raw 400-fault sample and the 90 targeted changes are
different experiments. The sample includes timeouts and equivalent edits.

An observed return only establishes that the function ran. The former
missing-return count came from deleting a name from a set. The group now
records real witnesses and checks all adapter entries in separately
instrumented binaries. When one correct return is replaced with a wrong
value the caller must fail. When a test double instead discards that
value and supplies an earlier passing trace, the caller must pass and
the fault detector must reject the double. The test also uses two
answers calculated explicitly in Rust. These interventions establish
sensitivity to individual results on particular inputs. They cannot
exclude every possible partial bypass on other inputs.

## Wide coordinates and storage

A compact paragraph with three requested cells around 2^32 reproduced
a line_begin failure without allocating a giant paragraph. Rebasing the
visual loan leaves line-relative offsets in K, with the host restoring
the absolute origin. The comparison includes a range ending at usize::MAX.
Direction input crosses the ABI in 1 MiB pieces. A pure LTR job can emit
finished pages without losing bracket history. Mixed input may rewind
and retains one global run and isolate domain. The direction tests
compare real strings crossing the page edge, both with checkpoint output
and with compaction requested. A separate native test supplies 4,096
loans of the same ASCII buffer to one compact job. It measures the
aggregate length accepted without an equivalent 4 GiB Rust allocation.

Direct CSS uses 64 KiB UTF-8 loans. One cursor follows tokens and one
looks ahead to the next grapheme boundary. A test puts the first Thai
scalar across the nominal cut and follows it with 65,536 combining
marks. Both the provider count and break rows must agree. Single native
arenas are bounded by INT32_MAX rows. Very large mixed paragraphs and
lines, word tables and Flow projections still have that restriction.
See [BLOCKERS.md](BLOCKERS.md) for the failed nested-arena probe. An
independent resolution per page would change the bidi result.

## Joint build

The smaller engine adapter loads the public join alone. It failed when
that join included a streaming reader that called a private word search.
The reader now travels with the private helpers. The replay, sweep and
native owner builds use the same group order. The nine groups in
GROUPS.tsv order build 1,493 symbols. The joined K SHA-256 is
`b88ffdf5311335bcdbb9a208e2072ceb3ab43f7695a6c71d4d8c647302bba20b`.
Both targets report 1,776 Lean approvals and 1,100 residual sites. The
parent's stock and staged suites passed 81 engine, 3 balance and 12
typeset tests, with 40 required bidi returns observed. This supplementary
run used the parent build and suite functions separately from its ledger
assertion. The lead's inventory still counts the field after a final
newline. [NOTES.md](NOTES.md) requests physical line counts.

## Measurement and evidence limits

The [benchmark](bench.json) alternates optimized builds over 256 mixed
paragraphs and visual lines per process, discards one warmup and records
nine pairs plus a Rust repeat. Checksums agreed. The medians were 20.29 ms
for Rust, 42.73 ms for K and 18.57 ms for the repeat. The paired ratios
ranged from 1.16 to 2.85 with median 2.06. Maximum process RSS was
2,605,056 bytes for Rust and 2,719,744 bytes for K. K was slower in every
pair. This workload includes the ABI copies. It cannot isolate their
cost or reproduce the reviewer's 2 to 17 times slowdown on longer text.

[REPORT.md](REPORT.md) and [evidence.json](evidence.json) give the current
suite and verification counts. The native owners include much of the
portable program, so their Lean counts overlap. The comparison build
alone adds stock reference modules alongside the staged ones. Stock
engine and dependent tests run first, without those modules. Generated
cases favor short text and periodically add deep nesting. They supplement
the checked-in Unicode fixtures, boundary vectors, misuse tests and stock
suite. Four larger Unicode tests require external files. This rerun was
on macOS arm64. Linux was not independently rerun here.
