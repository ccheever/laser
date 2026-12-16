# Response to the independent bidi audit

The review confirmed all three rung 3 rows and reported no wrong answer
on the inputs run. The new tests reproduce the two accepted mutations
and the CSS replay gap. A separate small input exposed a real coordinate
overflow in the adapter. The K jobs and the adapter now take text in
parts. A remaining large-table restriction is described below.

## F1. Trailing places

[The visual recorder](oracle/visual.rs) resolves RLE, alef, bet, two
spaces and U+FFFC with automatic base. It checks base 1 and records the
same line for trailing positions 4, 5 and 6. At 5 the levels are absent,
3, 3, 1, 1, 3 and order is 5, 4, 3, 2, 1. Order alone misses this defect.
The trailing_places control changes the strict comparison to inclusive
and fails the visual replay. Both the K replay and native owner probe
read these records.

## F2. Observed calls and returned values

[The group driver](oracle/check.py) now calls runtime_calls.verify on
the actual witness directory after the unmodified suites. It has dropped
missing_return_refused. The shared lead harness is unchanged.

[The negative build](oracle/adapter_faults.py) collects public functions
from the staged Rust calls and generated owner bindings. It checks that
the corruption list covers exactly those functions. It first runs the
same binaries without faults, then requires both the selected marker
and a failing caller test for each skip, substituted error and successful
wrong value. Changes include bool statuses, offsets, returned buffers,
projection, accounting and callback replies. [Consumer tests](oracle/consume.rs)
check values that the first incidental caller did not always inspect.

Two separate scratch adapters use the Rust Paragraph::level expression
and the original identity map for a plain ASCII projection. Both call K
and discard a deliberately wrong answer. Their Rust tests pass with the
fault marker present. Both fail the ordinary corruption acceptance check.
The observed witness list, the per-entry controls and these two
substitutions have separate evidence fields.

## F3. Isolate overflow

[Embedding](oracle/embedding.rs) and [paragraph](oracle/paragraph.rs)
record 61 and 62 LRE/RLE pairs followed by LRI, RLE, PDI, PDF, a and
alef. The paragraph recorder includes auto, LTR and RTL. Dropping the
isolate-overflow condition changes the result after PDF. The
overflow_isolate mutation fails replay. A second test in
[guards.lsrk](oracle/guards.lsrk) checks PDF on both sides of PDI.

## CSS m9 and follow-up tests

[The CSS recorder](oracle/css.rs) adds space, exclamation mark, quote,
tilde and DEL before greater-than. The ascii_punctuation control fails
14 CSS vector batches without running browser_corpus. The synthetic
packet tests hold UAX admission fixed to distinguish an override from
the default decision. Additional tests cover every punctuation alternative
on the sampled line and three width comparisons.

## Limits and field transport

Before changing the adapter, generated::te_limits failed the
job.line_begin assertion on an empty compact paragraph whose three-cell
range crossed 2^32. Rust answered. Visual coordinates are now rebased
to the line origin. Tests include u32::MAX and usize::MAX endpoints.
The direction owner scans UTF-8 loans first for scheduling, can rewind
to the first loan, and keeps one isolate and run domain. Checkpoints
carry a page and a low byte offset. The pure LTR path publishes pages
while retaining bracket state and work charges. Compaction is paged too.

[wide.rs](oracle/wide.rs) lends one 1 MiB ASCII buffer 4,096 times
to one compact job, for 4,294,967,296 bytes. It checks the base and both
empty output counts. This is a native owner capacity probe. The Rust
differential uses actual strings crossing page boundaries. CSS direct
text uses separate token and cluster cursors, preserving lookahead
through a long combining sequence. Projected UTF-8 is returned in whole
scalars. A page crossing 2^32 is tested in both K readers.

The current compiler caps a single native arena at i32::MAX rows.
This still limits mixed-direction paragraphs, very long visual lines,
word tables and projected Flow storage. Arbitrarily large mixed text
was not demonstrated. The private K owner cannot hold a nested arena.
[BLOCKERS.md](BLOCKERS.md) contains the compiler output and
[NOTES.md](NOTES.md) gives the shared API request. There is no Rust fallback.

## Performance

The reviewer measured a slowdown of 2 to 17 times on long paragraphs.
The separate [group benchmark](bench.json) measures 256 mixed paragraphs
with the adapter and visual order, on a shared host. It measured a median
42.73 ms for K and 20.29 ms for Rust. The repeat Rust control took
18.57 ms. The checksums agreed. This smaller workload does not establish
a speedup on the reviewer's inputs.
