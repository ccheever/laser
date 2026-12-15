# Frame lifecycle and browser arithmetic

## Ownership

The solver job owns the frame handle. The K header keeps the live
state, question, fast and measured flags, whole-frame policy, slot
occupancy, saved-placement presence and recycle generation. The API
retains the actual tree, trait objects, borrowed styles, budget and
payload storage. An ABI request borrows one synchronous view. The
caller moves the requested payload and publishes its replacement in
K only on success. No job-visible key is derived from an array address.

Initialization charges once, leaving 63 steps for the initial call.
A subsequent call can use 64. A failed charge leaves the question
pending. A forced break in a nested baseline-aligned scrolling row
can refuse the question before layout creation. Independent layouts
can retain children. Only an initial layout can consume placements.
Pool and recycle both retire a draft. Only pooling can take scratch
from an active layout. A layout constructor consumes a saved placement
even when it refuses. The adapter takes the K slot first. A private
second-take test covers that ordering.

The browser example uses the original integer units and factor bits.
The K field reader decides when a row ends, checks signs, syntax and
overflow and produces binary32 pixels. It validates UTF-8 with the
published base snapshot. A header can finish a row without items.
Extra item tokens are ignored after the seventh. Only a carriage
return immediately before a line feed is stripped. A destination
shorter than the requested byte count is left untouched. Two API
calls lend exact output storage for the constant table or moved row.
The example's public input is already a Rust str. Malformed grammar
still causes failure. The adapter translates the refusal to a panic
without promising private standard-library panic wording.

## Checks and missed cases

The fixture has 577 rows. The unmodified tests exercise both factories
on the full table and a mismatch in the first row. The latter must
short-circuit the second call. The observer records actual sizes and
the browser's expected numbers at that comparison. A supplementary
reader uses Rust's split, parse and from_str_radix rules so the test
can also compare rejected inputs without unwinding. Every check runs
the seeded generator, including all byte values, invalid UTF-8,
control characters, empty fields, extra tokens, both signs, overflow,
odd line endings, nonzero offsets and million-digit runs of zeroes.
It prints the full first difference. Tests compare integer data and
pixel bits exactly, including factor NaN payloads preserved as data.

The first sample missed an unknown operation code that fell through
to nested-scroll detection. The added raw case makes nested detection
return true while the unknown operation must return zero. A weakened
digit range also survived the original committed vectors. A decimal
A has value ten. Cases now exercise that equality in direction,
measurement and bound parsing. The first attempt at a short-output
check spent minutes formatting a diff of the entire 90,144-byte table.
The test now identifies the first mismatching byte. The interrupted
run contributes no result to the final mutation count.

A vertical-offer parity case exits inside the API job before flex can
allocate a frame. The full integration invokes the vendored API's
writing-mode rule at that boundary and observes the Rust predicate
separately. The tests of the two writing modes remain unchanged.
The direct diagnostic, distribution and item tests belong to earlier
groups. The Wasm test runs its own linked example under Bun. It does
not produce a second host trace.

## Ergonomics and language

The shared record works as a persistent owner across the C ABI.
The positional request and response slices still make the caller
responsible for remembering which decision is in word zero. A local
array of six words is small enough to avoid a heap allocation. The
record and slice limitations already have a [design trial](../record-arrays.rfc.md).
No further syntax change is proposed. The lane brief excludes
independent reviewers. Astra 6.3, Fable and Neon seats remain open.

## Baseline on 9d7587d8

[observed] The [samples](oracle/pin9d7587d8-frame-drivers.csv)
are 20 rotating pairs after four warm-ups per program. Each process
runs a Cargo release build. The control is a second invocation of
shipping Rust. The matched arm retains Rust's frame and example but
uses the other eight K groups through the same ABI. The linked arm
also uses the K frame, API writing predicate and example. Memory is
peak process RSS from wait4. Times include startup. The sixth and
fifteenth sorted ratios give about 95.9% median coverage for
independent samples. Contention on this shared host makes that an
approximation.

| Workload | Median ms, shipping / matched / linked | Linked / shipping | Linked / matched | Control / shipping | Peak KiB, shipping / matched / linked |
| --- | --- | --- | --- | --- | --- |
| pool | 14.553 14.149 21.805 | 1.508 [0.902, 2.377] | 1.206 [0.739, 2.237] | 1.055 [0.637, 1.576] | 2544.0 2592.0 2592.0 |
| moved | 18.499 21.492 28.42 | 1.645 [0.964, 2.068] | 1.467 [1.077, 1.963] | 1.112 [0.870, 1.469] | 2544.0 2528.0 2480.0 |
| share_edges | 28.798 54.931 68.308 | 2.086 [1.695, 2.500] | 1.108 [0.859, 1.524] | 0.957 [0.790, 1.400] | 3904.0 4160.0 4376.0 |

The pool driver cycles through all three questions and five factories
for 120,000 pool and recycle pairs. Its checksum is 10713515447144598912
in every arm. The moved driver makes 80,000 edited strings, checksum
15995786065391926016. The integrated example runs 577 rows and a
one-unit mismatch. The shipping, matched and linked executable sizes
were 948,368, 1,082,320 and 1,181,808 bytes respectively.

[inferred] The control spread on pool is large. The integrated
comparison is slower than shipping and inconclusive against the
matched stack. The added linked memory cost and lack of parity rule
out adoption. No production code was replaced.

## Separate pass on the integrated driver

[observed] The [untimed profile](oracle/pin9d7587d8-frame-counts.csv)
counts 982,376 generated binding calls. The bracketed entries give a
breakdown of fx_f_run and are excluded from the total. Of the crossings,
326,932 enter fx_layout_route, 196,963 enter fx_layout_dispatch and
162,017 enter fx_f_run. This last group includes 113,870 budget and
step requests. The field reader accounts for 3,373 calls. Frequency
is evidence for where to investigate. It does not measure CPU time.

The tuning experiment forces the route, dispatch and f_run shim
functions to inline. It keeps K's slice preconditions, checks, call
order and ownership unchanged. The stock, duplicate stock, matched,
linked and tuned programs run in rotating order after five warm-up
rounds. No counters are active during timing.

The [paired rerun](oracle/pin9d7587d8-frame-tuned.csv) uses the
previous interval convention. The four median values are shipping,
matched, linked and tuned in that order. Both fixture checksums still
agree. The two linked variants have the same file sizes. On this
host the executable text differs for pool and share_edges. For moved
the text is identical, which makes its apparent difference a useful
check on measurement noise.

| Driver | Median ms | Tuned / linked | Tuned / shipping | Tuned / matched | Control / shipping | Peak KiB |
| --- | --- | --- | --- | --- | --- | --- |
| pool | 10.533 / 11.310 / 15.322 / 15 | 1.029 [0.646, 1.258] | 1.369 [0.946, 2.053] | 1.033 [0.830, 2.020] | 1.010 [0.627, 1.744] | 2544 / 2592 / 2592 / 2576 |
| moved | 13.638 / 16.337 / 31.124 / 30.524 | 0.946 [0.745, 1.078] | 2.105 [1.222, 2.483] | 1.551 [1.110, 2.215] | 1.291 [1.009, 1.638] | 2544 / 2528 / 2496 / 2496 |
| share_edges | 26.771 / 54.959 / 62.761 / 54.072 | 0.892 [0.655, 1.042] | 2.308 [1.929, 2.561] | 0.956 [0.888, 1.375] | 0.909 [0.738, 1.055] | 3888 / 4144 / 4368 / 4392 |

[inferred] The point estimate for the integrated program improves,
but its interval against the original link includes a slowdown. The
tuned link takes over twice the shipping time and needs more resident
memory. The production adapter in the tests retains normal compiler
inlining. The next experiment should batch routing only where a
credit boundary cannot intervene. It must retain the per-credit and
refusal vectors and rerun the matched and shipping comparisons.
