# Independent audit response

## Round 3 at 03cc742837

The reviewer confirmed the coverage table and found three gaps in the
evidence. The new gate keeps the file statuses and tests the two K
mutations and the two adapter substitutions directly. The comparisons
still exercise a partial overlay. The review found no divergent result
in the unmodified implementation.

### G1 — first authority byte

[The session collector](oracle/session.rs) now asks Rust for the origin,
grant refusal and summary of the leading-`@` example. It also covers the
ordinary authority, a one-byte username and multiple delimiters. With
`https://@a.example/x` the expected origin is `https://a.example`.
Both [the direct generator](oracle/generated.rs) and [the public API
generator](oracle/grammar.rs) now produce leading delimiters.

[The mutation list](oracle/mutations.tsv) changes the start of the scan
from `u.host` to `u.host+1` in every full check. I also replayed the
reviewer's edit on a copy of the entire portable replay file. It failed
two of 177 groups. A separate release build with that edit broke the
direct comparison at input 15. The extra userinfo byte survived in the
mutated output.

### G2 — keys outside an object

[The encoding collector](oracle/boundary.rs) covers bare `"k":true`,
the same key after an empty object and after an unmatched closing brace,
a valid depth-one key, a depth-two key, and duplicate names inside and
outside braces. The session collector checks the bare three-field
session against its braced counterpart. Both generators now include
inputs with the opening brace missing.

The recurring gate changes `depth!=1` to `depth>1`. In the separate
unsliced run the mutation failed two groups. The release comparison
failed on the first generated record when the mutated reader returned a
field from a fragment. The stock reader returned None.

### G3 — dependence on K results

[The selector table](oracle/controls.tsv) names a probe and fault mode
for each installed method. [The driver](oracle/controls.py) enumerates
the actual installation list and requires a one-to-one match. In its
first run the probe must reproduce the Rust answer or pass the stock
test suite. A fresh process changes a successful K return while the
selected method is active. A request constructor gets a changed stream
bit in its output buffer. Depending on the method, the changed answer
must be observable in the result bytes, a Rust assertion or a failed
test. A timeout, compile error or arbitrary signal gives no credit.

[The fallback generator](oracle/bypass.py) makes a second, disposable
workspace. It compiles the original Rust bodies into a switchable
control build so the 207 experiments can run separately without 207
Cargo rebuilds. The switch records that the chosen original body ran.
The four opaque iterators are boxed in that build. The two tree lookups
use the original reexports. The eight retirement entries share one
restored Rust module because the handles, derives and drop behavior
depend on the original private representation. Each has its own
perturbation in the measured overlay. The control build never supplies
answers to the measured overlay.

The two reviewed substitutions actually call K, discard its return and
run the original Rust body. The probe checks the corresponding output
line and the successful K trace for both. For `unbase64("YQ==")` the
perturbation changes `Some([97])` to `Some([])`. For the loopback
callback with port 1234 it changes the tuple to `None`. The Rust
fallback keeps both original answers, failing the result dependence
requirement. The remaining substitutions test direct Rust bypass. The
older edge gate and four original named result probes also remain.
See `rung3.result_controls` in [evidence.json](evidence.json) for each
case, its selector, outcome and fallback verdict. This demonstrates a
dependency per method. A panic on a deliberately malformed ABI result
gives weaker evidence than a changed public value. It does not establish
that every branch or every nested K return is necessary.

### Reproduction and remaining scope

Compiler 3214567e uses test report version 2. [The checker](oracle/report.py)
requires a complete entry for the requested path and reconciles every
test status. It rejects invalidated tests, incomplete runs, fuel exhaustion
and entry errors. Mutation tests require exit 1 with a real failed test.
The main check collects fresh Rust vectors and uses Cargo artifact
messages and the pinned workspace's thin LTO settings. The separate
K-only build uses the committed cases with no Rust tree.

The stale list predates the last refresh. All twelve vendored base
directories already match snapshot 007, including the files named in
that list. Both check modes verify actual bytes against the newest
snapshot. No platform math, serde derive, new Unicode table, doubling
allocator, configurable integer overflow policy or signed-zero min/max
choice was introduced. Host loops and scratch buffers still have finite
memory and u32 loan limits. Boundary tests exercise integer conversions,
not multi-gigabyte allocations. Only the macOS arm64 check ran here.

The new standalone native session for the partial source row owns a
synchronous answer table and registration IDs. The actual cross-thread
closures and shared map in the Rust-facing adapter remain Rust work.
[Coverage](coverage.csv) separates those two paths.

The [mutation samples](oracle/kmutate.tsv) cover 32 local implementation
files. Of 1,255 edits, 1,233 were refused. Each of the 22 survivors has
an [equivalence argument](mutation-survivors.tsv). The [input snapshots
and pins](oracle/sweeps.json) separate 29 retained samples from this
round's three runs. Auth and native slots each refused 40 of 40.
Encoding refused 37 of 40, with three equivalent edits.

## Previous rounds

Both reviews examined the port before the current changes. The finding
numbers below refer to AUDIT.md, with the earlier AUDIT-2.md numbers in
parentheses. The local branch claims no independent approval.

## F10 and the dependency refresh

The first corrective commit refreshed the twelve direct and nested
base directories to snapshot 006 and lowered the ten disputed rows.
The subsequent shared interface update tracks snapshot 007.
Both modes of `check.sh` call `oracle/base.py` to check every copy against
the repository inventory before compiling. The other selected vendor
sources were refreshed from 513a16a27. No private edits were made to
their algorithms or types.

## F1–F3 (earlier 1–3) — grant and auth results

The new stock cases in `oracle/session.rs` and the deep cases below
produced 71 differing records out of 2,093 against the old overlay.
After refreshing grants, six URL comparisons still differed. The seam
now trims ASCII C0 and space from URL ends and removes embedded tab, LF
and CR before calling the origin reader. Listener recognition still
uses the original input.

The cases exercise invalid xn--zn7c labels, a soft hyphen in the prefix,
a 1,005-character label with a soft hyphen, C0 at both ends, control
characters inside a URL, non-HTTP schemes and a wildcard followed by a
path ending in a star. The collector compares validation text, the
ordered scan, normalized JSON including its seal, admission and auth
decisions. The wildcard case now reports the whole-leftmost-label rule.
The main mutation list changes each trimming bound independently.

## F4 (earlier 4) — existing JSON trees

The adapter now lends an iterative preorder traversal with keys,
child counts and typed scalars. K imports the loan through the shared
js/value tree reader. Pointer results identify the original borrowed
node, and K extracts both GraphQL strings. There is no text round trip
or JSON parser depth check on this path. The text parser keeps its own
limits where text is the actual input.

`oracle/fetch.rs` compares array and object chains at 126, 127, 128,
129, 140, 200 and 512 levels. It also tests an unrelated deep member
beside an error with a message and extension code. Hosted tests cover
missing nodes, malformed loans and exact and insufficient output space.
The hosted Wasm run includes both private js/value tests.

## F5 and F8 (earlier 5) — scaling

Duplicate detection now inserts each decoded key into an arena-backed
byte trie. Sibling search is bounded by the 256 possible byte values.
A terminal bit distinguishes a prefix from a duplicate. It no longer
decodes the preceding keys again on each insertion. The root allocation
failure is tested separately. Validation walks the spec once and uses
the vendored entry parser and first-error text. It has no need to
materialize and repeatedly insert a sorted grant set.

`oracle/entries.rs` checks unique keys, an escaped duplicate at the end,
and session parsing for 500, 2,000 and 5,000 added keys. It validates
2,500, 5,000, 10,000 and 20,000 origins and checks the exact error on
a bad final line. See `rung3.scale_ns` in the evidence. The key columns
are duplicate detection and session parsing. The line column is validation.
The assertions concern answers. Timings are samples on a shared machine.
Seven further alternating runs gave median overlay times of 0.491 ms
for 5,000 keys and 12.072 ms for 20,000 lines. The raw samples and
both sets of medians are linked in [research.md](research.md).

## F6 (earlier 7) — bypasses

The old check could pass after a dummy ABI call. Each of the 207
installed methods now has required named calls in `oracle/edges.tsv`.
The trace follows nested calls on the same thread. It wraps the actual
execution of lazy iterator and callback bodies. The gate rejects a
missing method, a missing named return or a table-size-only record.

The collector exercises nonempty declared grants, all failure names,
grant iterators, query pairs, hosted calls, number pieces, listener
paths, socket tickets and the other previously missing public methods.
Supplemental overlay probes assert the private socket scheme, state
conversion and Store presence transitions whose parent methods have
also been replaced. These are separate from the untouched Rust tests.

Four negative controls change one successful K result at a time and
require a change to that method's public answer. I also reproduced the
reviewers' four adapter edits together in a temporary integrated copy.
Returning None for from_name and an empty vector for declared lost their
expected results and calls. The Rust bodies for field_str and redacted
returned the correct answers after a dummy call. The trace lacked
seam_encoding_str and seam_grants_redacted respectively, even though
field_str also reached the real after_key helper. All four edits failed
the new requirements. A named trace alone does not prove every branch
uses its return. The four result controls address the reported bypasses.

## F7 (earlier 6) — auth mutations

The main gate seeds all four edits. Tests compare unequal-length
prefixes including an empty first argument, loopback port strings
beginning with x or plus, exactly 500 and 501 ASCII and multibyte
characters, and login and callback URLs with userinfo. Each mutation
must compile and fail a test on the three-arm runner. The separate
seeded sample also rejected all 40 auth mutations.

## F9 — reproducing the guard set

The six portable audit guards and the hosted untyped-value guard now
run in the positive replay and participate in mutation selection.
The main and sampled runners share forced Plan failures, an allocation
failure and an isolated admission test that forces the underlying
checker to permit everything. Additional short-buffer and codec tests
exercise fresh survivors. The guard names and injected calls are in
the evidence. `oracle/audit.sh` reruns the separate per-file sample.
Across the 30 local implementations, 1,153 of 1,175 seeded edits were
refused with zero timeouts. The two smaller populations were all 17
edits in lib and all 38 in fetch_template_native. The complete list is in `oracle/kmutate.tsv` and each survivor
has an entry in `mutation-survivors.tsv`.

## Scope

The public API generator supplements the original direct ABI million
rounds. It compares stock and overlay release builds, including failures,
and can replay the first mismatched block with the concrete inputs.
The fixed collector compares its full output byte for byte. Test inputs
and sizes are finite. The check has been run locally on macOS arm64.
See `coverage.csv` for the remaining Rust work per file.
