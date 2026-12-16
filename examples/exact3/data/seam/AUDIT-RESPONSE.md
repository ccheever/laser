# Independent audit response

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
