# JS admission port

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-14

## Measurement plan

[observed] The coordinator's revised instructions limit the benchmark
to one workload run once. Use the matrix shorthand rewrite with fresh
input loans, scratch allocation, full Rust result materialization and
drop. Compare five alternating process pairs and report the raw times
and peak RSS. Keep Rust deployed. This is a smoke measurement, with no
adoption claim. Earlier predicate and lexer measurements below predate
that change. Their loops are preserved in commits bf3730a3 and 77b947c0
respectively and removed from the correctness gate.

No reviewers permitted by the lane brief. Astra 6.3, Fable and Neon seats
remain open. All assessments here are the author's.

## Predicates

[observed] oracle/thin.sh compared both predicates on four reports,
ran the unwrapped trap assertion on three native/Pilot arms and Wasm,
and rejected accepting one trap (0/1). Lean approved 3/3. No heap
allocation on either side of the predicate. Times in ns per 500,000
calls, Rust / K / Rust repeat, include K FFI and status handling.

```
177292 349875 190916
175125 348208 169375
160375 347166 177833
177167 344500 176416
177250 349417 177166
184042 356292 177166
```

[inferred] K took roughly twice as long. Inline Rust and the extra
foreign call make this weak evidence about the predicate itself. The
syntax needs no change. Keep counts with the full report in K.

[observed] Initial archive creation failed with "ar: illegal option -- D".
Compile emitted C directly. System rustc 1.97 gave "error[E0514]: found
crate exact_js_admit compiled by an incompatible version of rustc".
Resolve rustc from the reference directory (1.100.1).

## Lexing

[observed] The token oracle builds the unmodified private lex.rs as a
test module. 1,686 streams matched token kinds, order, cooked bytes,
lines and spans or refusal spans. The public oracle below checks complete
diagnostics. Two direct K tests passed on three arms. Lean approved
282/424 sites with the probe and retained 142. Initial checks rejected a
shared cursor field alongside an exclusive argument (LSR1003). Taking a
scalar record snapshot first worked. The arena runtime is gated out in
laser-emit-c/src/rt_h.rs under LASER_FREESTANDING. Indexed columns in a
borrowed region work on both targets. K owns the reservation and stack
cursors. The Unicode table is offline character property data from
the reference toolchain. K does the search and all decoding.

[observed] The early oracle/lexer.sh used a 43-byte template function. K reserves
3,283 bytes of scratch per call. Rust grows a Vec and individual Strings.
The timed Rust arm omits the boundary UTF-8 check and both include drop.
Raw ns per 10,000 calls in the order Rust, K, Rust repeat follow.

```
3784584 2806667 3577417
3291708 2741042 3422708
3352875 2640084 2554625
3452917 2649917 3440250
3416667 2663500 3464709
2924750 2431875 2992000
```

[inferred] K was faster in the first comparison across these six
pairs, with one reversal against the repeat. The allocation strategies
differ and this omits policy and output. No adoption conclusion.
Keep the existing syntax and check the full path before proposing changes.

## Expression helpers

[observed] A three-arm test checks optional access, nested template
concatenation, a nested destructuring target and the unsigned shift
grammar. A fixed 32-word stack covers the reference's 64 levels because
each nested expression charges an atom and expression. The cooked span
can be reused for a successful constant since only string tokens in
that grammar contribute bytes. No recursive calls or extra allocation.
Measure these private helpers in admission below. They do not provide
a separately usable admission result.

## Integrated correctness and ownership

[observed] K computes every token, stack transition, constant key,
capability decision, finding, label, count and replacement. The caller
provides three backing regions and controls their lifetime. The K entry
points certify no heap allocation inside the loan. Indices are bounded by
the reservation before lexing. Cooked data never outlives its source call.
The only published value is an owned prefix of the destination. K writes
its header last and returns a length. A refusal to publish may have
modified scratch and destination. Retry from zero. A syntactically invalid
module instead publishes a single lexical refusal and no rewritten text.

[observed] [The oracle](oracle/check.rs) checked 1,942 sources, two
origins, eight grant masks and both functions on native64. Wasm32
matched the resulting 62,144 calls including exact-fit outputs. The
private lexer matched all 1,942 token streams or error locations. The
native check also made 212 one-byte-short calls and verified successful
retry on the same storage. K tests checked invalid origins, invalid
UTF-8, short storage, predicate behavior and private helper results.
The 20,000-level case remains intact. The initial three-arm run was
stopped after Pilot spent about a minute cloning large slices. Moving
the unbounded punctuation stores and matching reads into their loops
let the case finish. See the lane BLOCKERS.md for authoring friction.

[observed] The final library has 545 Lean approvals and 282 residual
checks out of 827 on each target. Retained checks include nonlinear
indexing and cursor arithmetic. These counts cover portable claims,
not equality to the reference, resource availability or host ABI safety.
The reference is unchanged. The Rust adapter converts a returned tag to
one of four lists and interns exact reason bytes against compiled literals.
The K report determines both admission and rewrite success.

[observed] Local helpers include UTF-8 validation, scalar decoding and
encoding, Unicode alphabetic and numeric classification, escape hex
decoding, byte appends, packed token storage and fixed-capacity parse stacks.
The case tables in the merged base tree do not provide the identifier
properties. No numbered base snapshot was present at merge ede7efbc.
The property data is regenerated with rustc 1.100.1 and compared on
every run. No dependency on another Exact3 implementation was needed.

## Misses and disposition

[observed] The first mutation pass ended with
`AssertionError: ['escape']`. One vector containing a quote and
backslash was app-authored, so no trap string was emitted. The added
dependency-origin vector uses the same source and requires the exact
rewrite. The K code was unchanged. The new vectors also include all
191 original calls, 336 other boundary calls and 64 random calls.
A first direct integration link failed with
`error[E0463]: can't find crate for exact_js_api`. Including the
Cargo-built dynamic macro dependency directories resolved the link.
I stopped an initial evidence run to count the terminal empty line
as the brief does. Earlier compiler diagnostics included LSR1003 for
cursor aliasing and `error: 'short bool' is invalid` for a C keyword
field. Renaming the field worked on both targets.

[inferred] Keep fixed-width storage and existing K syntax in this
experiment. The large scratch reservation, Pilot's argument copies and
the C keyword collision warrant implementation work before changing
the language. No language change is proposed. A borrowed token-row view
would reduce manual offsets if the existing form could cross both ABIs.
Keep the integrated memory and throughput comparison open. The caller's
worst-case scratch reservation is 73n + 144 bytes, excluding output and
the adapter's Rust lists. Oversize sources are outside the portable
domain. A full bundler, allocation failure under OS pressure and actual
execution of the rewritten JS are outside this comparison.

[observed] [Final evidence](evidence.json) records 592 exact vectors in
37 three-arm groups, plus 18 direct tests and a separate one-test
predicate build. All 55 independently compiled Wasm mutations were
refused. The escaping mutation now fails on vector zero with an
equal-length byte mismatch. The thin predicate build separately rejects
accepting one trap. Four unchanged matrix tests and two unchanged
exact-js-prelude tests passed with the adapter. All four inventory
files reach rung 3. No independent review was run.

## Shorthand rewrite baseline

[observed] One invocation of `./check.sh bench` on the host in
evidence.json used the matrix dependency function returning a shorthand
window property. The two optimized binaries used the same public API,
checked one complete rewrite before timing, and consumed each result
with black_box. Both include allocation and release. Rust used opt-level
3 with thin LTO. The adapter linked the generated native C compiled
with Clang -O3 and floating contraction off. Each row contains a pair
of independent process runs, alternating first arm. Peak RSS from
macOS time includes process overhead. Columns are Rust then K.

| Rust ns per 20,000 | K ns per 20,000 | Rust peak bytes | K peak bytes |
|---:|---:|---:|---:|
| 15290916 | 17085583 | 2965504 | 2801664 |
| 15129000 | 14712958 | 2867200 | 2801664 |
| 17205958 | 13914708 | 2932736 | 2785280 |
| 16455000 | 14671500 | 2949120 | 2801664 |
| 18082125 | 16867250 | 2965504 | 2768896 |

[inferred] The median paired elapsed change was −6.72%, with observed
changes from −19.13% to +11.74%. The median process peaks were
2,949,120 and 2,801,664 bytes. One short workload, five pairs and a
shared machine leave parity unresolved. This comparison includes
the Rust adapter and different storage strategies. No tuning pass
or downstream timing was attempted. Retain shipping Rust.
