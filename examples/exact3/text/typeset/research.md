# Typeset experiment

The Rust recorder captures the 12 boundary tests and seeded inputs before
the K implementation. The unmodified reference tests also run separately.
A first capture saw the inner reader before SeededLines edited the result.
All three K arms returned false on that trace. The recorder now observes
the outermost callback. The law compares complete messages, including the
invalid usize::MAX test's decimal text. Its high word travels separately.

A single function combining the cluster partition search with per-cell
checking failed Lean cutpoint checks in coverage and its callers. Moving
the searches and whitespace boundaries into functions and counting cell
indices explicitly succeeded. The freestanding linker reported undefined
symbol __multi3 on a checked variable u64 product. The display writer
guards multiplication by division first. That earlier issue no longer blocks a row.

For the timing smoke run, compare the complete public law call on a fixed
mixed-direction paragraph with tabs, CRLF and a directional mark. Include
K projection, scratch allocation and destruction. Use release builds and
check every result. Record allocation separately.

## Ownership and evidence

The local exact-text subset in flow.lsrk and law.lsrk covers cell indexing,
tags, hidden characters, whitespace and source mapping. It uses the
unchanged base text snapshot's scalar decoder and encoder. The join
extracts those two functions. printable.lsrk holds reference Unicode
escape transitions. K owns lookup, formatting and the decimal expansion
of raw units. The local layout subset handles saturating pen addition,
binary percentage and pixel indent conversion, and renewed maximum
budgets. The protocol leaves actual preparation, shaping, line construction
and exact authored percentage arithmetic with the separate dependency
services. There is no claim of a standalone K text engine or of native
pointer lifetime proof.

The first randomized exclusion callback returned a permanently narrow
segment. The reference engine kept asking for the next band, and I
stopped the run when its trace grew without bound. The comparator now
models a finite-height float, offers the full width below it, and fails
at 1,024 callbacks. This does not establish termination when no segment
ever fits. The additional 512 paragraph trials compared 141 refusals,
1,849 first-line or rewound results, 575 exclusion calls and 734 law
results including edits to glyphs. The fixtures include 357 law calls.
The current 15 crate tests and two base regressions pass on three arms
and Wasm. Lean approves 271 of 577 sites per target. The remaining 306 keep runtime
checks. Packed indices and variable arithmetic account for many of them.

The audit found quadratic time on reversed runs. Both sorts now use
heapsort with the input index as a tie breaker and a linear fast path for
ordered inputs. The worst case is O(n log n). An initial combined order
scan and heap loop failed the Lean cutpoint gate. Factoring the order
scan into its own function passed both targets. Rust's unstable sort need not choose
the same tie order on large malformed interval lists with duplicate
bytes. The vectors exercise duplicate intervals but do not exhaust that
case. No shipping replacement is proposed.

## Long lines after the audit

One release comparison on Apple arm64 with rustc 1.100.1, in microseconds
for one law call including projection. The vectors assert the line and
glyph counts and check descending source order on Hebrew input.

| Text | Glyphs | Rust | K |
|---|---:|---:|---:|
| Hebrew | 20,000 | 374 | 2,801 |
| Hebrew | 60,000 | 1,153 | 9,452 |
| Latin | 20,000 | 373 | 1,558 |

The audit measured the old insertion sort on a different Linux host.
These timings measure the new implementation locally. K is still slower
than Rust. The growth over the two Hebrew inputs was about 3.4 times
for three times as many glyphs.

## Baseline

Apple arm64 microseconds per 10,000 public law calls. The columns are
Rust, K including the adapter, and another Rust run as a noise control.
The first two alternate execution order. Both use release builds,
the same prepared lines and exact success checks.

```
4897 10663 4700
4934 10526 4894
4805 10603 4814
5014 10011 4560
4520 10062 4652
4780 10561 4606
4742 10750 4754
```

K was slower in every pair. The separate allocator probe saw 384 Rust
and 4,024 K peak requested live bytes above the baseline. That includes
packing, scratch and output loans, excludes prebuilt lines and stack,
and does not isolate the cost of the checker from its ABI.

A bounded repeat of the exclusion probe matched all 65 calls through the
first open band. Both sessions returned to one shaper reference after
two cancellations. The first evidence writer expected one result per
Cargo command and refused a combined two-suite run despite both passing.
The integration script now runs the two dependent suites separately.

## Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2

The unedited check passed 12 tests and 80 runtime mutations. Its Lean
count was 269 of 573 on each target. The revised check runs 85 runtime
mutations. Both runs reproduce the same Rust archives.

The public records now cross a real module boundary. The adapter lost
its second object bank and handle array. One K cursor now controls both
foreign writes and the K buffer writer, whose private precondition
requires a writable slot. Default indent uses the actual offer flags
and f32 bits. A signed zero percentage still resolves against the width.
A signed zero px with neither flag leaves the supplied offset alone.

One million distinct generated texts went through stock and adapter
lines, paragraph, next_line, rewind, rest and law. The first five letters
come from the low 20 bits of a full-period generator. There were 400,964
altered glyph advances. The separate 400 offer comparisons include both
signed zeros, both infinities, a NaN and signed subnormals. A live trace
checked 18 binding calls. Returning stock lines instead passed value
comparison and failed the trace as required.

An exported operation parameter still fails with LSR0105 on native64
and wasm32. Open ParagraphLines implementations and borrowed shapers
cannot be enumerated by a private named operation. The Rust service
loop retains the context while K selects each request. Rust still owns
the public session wrapper, the borrowed objects and the output vector.
The direct callback reproducer accompanies the lane blocker report.

### Mutation samples

The unchanged flow and printable files retain their samples of 40 and
zero from 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe. One flow comparison
is equivalent. On the new pin the default samples for law, diagnostic,
paragraph, types and vendor/base/text were respectively 40, 40, 40,
zero and 40. The two paragraph survivors are equivalent. Six surviving
decoder or encoder edits failed after adding the codec test. The final
vendor sample rejected 15. All other 25 change code outside the two
functions linked into this crate. The extracted functions were identical
on each edit. See mutation-survivors.tsv for the full current list.
The two vendor regressions run separately from the production probe.

### Release smoke run on this pin

The same workload gave these microseconds in Rust, K, Rust control order.
The shared host was noisy. The medians were 8227, 18995, 8311 respectively.

```
5849 15163 5559
10112 18995 9253
8227 30862 4915
4711 23010 10246
8151 18253 18086
24636 22736 4472
8481 17458 8311
```

Peak requested live bytes were 384 for Rust and 4,024 for K.
The unmetered 60,000-glyph Hebrew law call took 1,182 microseconds
in Rust and 9,799 in K, including projection.

## Round 3

The first 15 crate tests accepted the four audit edits independently.
Adding 17 observations from the unmodified Rust crate and testing a
truncated packet directly refused all four. Items::push_text exposes
the one-byte overlap through independent source offsets. No private
Flow field needs to be changed. K also owns the transition from the
open reply to a ready collection or refusal. The open trait call itself
remains a Rust effect. Lean approved 272 of 578 production sites on
both targets. There were 17 crate tests and two base regressions.

The same release workload on the audit pin gave these microseconds
in Rust, K, Rust control order. The three medians were 4649, 10453, 4673.

```
4668 10770 4542
4649 10453 4643
4506 10840 4684
4589 10485 4566
4633 10109 4690
4703 10224 4673
4697 10237 4752
```

Peak requested bytes were 384 for Rust and 4,024 for K.
