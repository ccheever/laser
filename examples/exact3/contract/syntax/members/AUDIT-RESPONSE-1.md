# Response to the independent members audit

The audit covered the nine members files at 513a16a27. The fixes are in
e6ebcc35b and 4e5b06b00. The compiler and Rust version used for the
rerun are recorded in [evidence.json](evidence.json).

## F1 · Argument numbers above 32 bits

I added the input to the reference driver first. At 2^32 the old adapter
failed with `argument index exceeds u32: TryFromIntError(PosOverflow)`.
The previous oversize panic expectation was wrong and has been removed.
Release Rust produced both diagnostics below.

~~~text
argument 4294967297 of `foo`
argument 4294967296 of `.trim(…)`
~~~

The argument ordinal now travels as a u64 through the adapter and
cs_argument. This value is printed, never used to index storage. K adds
one with unsigned wrapping for a free function, matching the release
profile at usize::MAX. Method and length diagnostics use the original
ordinal. Fifteen new Rust vectors cover foo, trim and length at 2^32,
2^32+1, 2^63, 2^64−2 and 2^64−1. The targeted suite also narrows one
ordinal back to u32 and requires the test to fail. The idioms row was
partial for the failing reproduction and is complete after comparison.

## F2 · Proving runtime dispatch

[The route check](oracle/routes.py) instruments the scratch Rust
bindings immediately after successful K status checks. The driver
collects calls independently from the adapter body being tested.
The stock and adapted Rust drivers run the same inputs and their answer
bytes must match. The stock Rust control must miss every required route.
The adapted driver must hit all 22 ABI entries. Separate keys distinguish
the two families of failure names and words, all 47 step kinds and all
91 payload layouts. That gives 160 required routes. Only Rust constants
use data extracted at build time.

I repeated the reviewer's fault in a disposable copy. Restoring the Rust
method_fix with nearest_method, take_marks with walk, and attr preserved
the Rust answers. The new check exited nonzero and printed the following.

~~~text
missing successful K calls: cs_method_fix, cs_param_attr, cs_take_marks
~~~

The clean adapter produced all 160 routes and the release Rust control
produced zero. In a second scratch test I deleted each of the 160 keys
individually. Every omission failed verification with the right name
despite identical answer files. A K symbol in the executable alone
cannot satisfy this test. No serde decoder, platform I/O or parser
has moved into the adapter. Rust continues to own the AST objects behind
borrowed handles, the projection into loaned slices and application of
the retention mask and returned permutation.

## F3 · Document and loan sizes

The coordinated [syntax plan](../PLAN.md) defines document indices,
slice lengths and IDs as u32. A byte count and a scalar used in a
diagnostic can be wider. The test adapter caps an overestimated output
capacity at the largest non-sentinel length. A plain parameter string
now requests exactly its length. This avoids rejecting a representable
output just because the worst-case escape estimate exceeded a loan.

A single input or packed projection larger than the shared u32 slice
limit still cannot cross the ABI. The largest text result is 2^32−2
bytes because CS_NONE denotes refusal. Checked conversions prevent
truncation. The Rust test adapter can panic beyond that domain. I did
not allocate a 4 GiB fixture. Coverage describes the shared document
domain. Unbounded native buffers would require a coordinated interface
change. The scalar cases above exercise the 32-bit boundary without
allocating a large document.

## F4 · Mutation sensitivity

The focused sweep now includes every captured view batch. Independent
K tests exercise the order of two roots, a component containing only
tasks, and equal then reversed range ends at u32::MAX. The negative
suite repeats M5, M6 and M7 against those cases. The other seven audit
mutations already failed against the existing vectors.

The [additional sample](oracle/review.tsv) ran kmutate on all seven
files with seed 73 and up to 20 edits per file. Of 140 edits, 138 were
refused and two were equivalent. Both are in
[mutation-survivors.tsv](mutation-survivors.tsv) at params.lsrk line 33.
The number renderer returns a positive byte length or −1, whose low
32 bits already equal CS_NONE. The default seed-41 check runs separately.

## Reproduction and remaining observations

Run `./check.sh` with the environment in [README.md](README.md).
The check verifies the four shared base files against the newest
snapshot before joining. The merged vendor files already matched 006.
Substituting text.lsrk from 003 in scratch failed this check.
The root ledger now excludes the nine group rows. The check takes the
compiler pin from the active environment, verifies the compiler binary
hash at both ends of the run and checks the Rust version. It no longer
uses a global pin file that can describe a different installed compiler.

[The seeded differential](oracle/generated.rs) compares K directly with
the release Rust library for one million cases per text input operation.
It exercises method names and repairs, wide argument ordinals, parameter
values and first-match lookups, sequence options, failure names and
lines, declaration and tool text, and mark extraction. It also checks
128 malformed single-byte inputs at the K boundary. The first differing
case reports its input and generator state. The batch runs separately
from the adapted driver so it cannot satisfy any runtime route check.


The fresh archive produced 137,307 calls and 1,394 distinct projections.
Both drivers agreed on 1,941 answer rows. Adding the 91 layout cases
gave 2,032 vectors. All 585 cases passed in native, sanitizer, Pilot and
Wasm runs. The 72 negative tests include 42 targeted faults. The adapter
passed all 167 syntax tests, one dependent test and both bad-cut panic
probes. The 23-source join built for both targets with RUST_TREE unset.
These checks ran on macOS arm64. Linux x86-64 remains unverified.

The standard sweep rejected 84 of 84 edits without timeouts. The
archive of the syntax tree and published base snapshots at 4e5b06b00
retained the same 631 file paths, modification times and SHA-256
hashes. The new evidence was copied from scratch after the check.
