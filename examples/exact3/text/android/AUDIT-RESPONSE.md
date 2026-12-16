# Response to the independent review of text/android

The review confirmed both source files and the Rust parity suite at
rung 3. The changes below address the four findings and the extra
field-length observation. The shipping Exact3 tree is unchanged.

## F1. Newest matching fallback window

[The additional Rust session](oracle/extra.rs) calls fallback twice on
`abc` with the same font at 12 px and weight 400. Its host assigns a
different hundred to each call. Three isolated shapes return glyphs
starting at 200, 100 and 300. The transcript checks all nine glyphs,
the host calls and consumption of both windows. The [Wasm control](oracle/mutations.py)
keeps the first match instead. It fails the replay before source
digests are checked.

## F2. Empty family stem

The same session registers `["family:", "Display"]` and requests an
italic custom stack. Rust asserts the host gets `stack:|Display:italic`.
[The vector](oracle/sessions.txt) records the exact bytes. The K replay
rejects changing the prefix test from at least seven bytes to more than
seven. Longer prefixes and literal family names remain covered.

## F3. A binding can run and its reply can be discarded

[The entry check](oracle/entries.py) links a second native K owner in
scratch. It omits one valid interior word boundary. The same adapter
must return `[0, 1, 2]` with the original owner and `[0, 2]` with the
changed owner. The check then seeds an adapter that calls both K steps
and independently filters, sorts and deduplicates the host answer.
It still returns `[0, 1, 2]` and fails the changed-answer comparison.
This test is specific to word boundaries. Every public entry also
has its original substitution control. Both `./check.sh entries` and
the full gate compare all adapter source digests with the reviewed
[manifest](oracle/adapter-hashes.json).

## F4. Catalogue scaling

[The K dictionary](fonts.lsrk) maintains an open-addressed hash table
and a direct offset for each insertion ID. It compares bytes on a hash
collision. Growth rebuilds the table at half occupancy. Suffix reads
start directly at the requested offset. The public shaper and fonts
share one K session until the caller exchanges the fonts. On rebind,
K transfers run caches separately from names, stacks and metrics.
The ordinary shape and fallback paths take no catalogue snapshots.

[The growth comparison](oracle/scale.rs) checks 1,000 through 8,000
distinct host faces, previous IDs after growth and the entire public
catalogue against Rust. It measures adapter allocation volume and fails
on superlinear growth beyond a factor of two over proportional scaling.
The host allocation counter excludes K's native arena allocations.
The exchange and caught-unwind tests still compare both implementations.

## Field extents and the host boundary

[Page methods](parts.lsrk) take scalar-aligned loans and carry 64-bit
byte and unit positions. K compares long names piecewise, selects their
handles and styles, translates positions, retains cross-page grapheme
state and reduces fallback ranges. The driver supplies the backing
bytes and makes a single host call per miss. JNI converts each page to
UTF-16 before NewString. [The differential client](oracle/pages.rs)
forces 64-byte pages. [The K probes](oracle/pages.lsrk) also cross
2^32 with logical offsets. A real string above 4 GiB was not allocated.
Single-loan packed wires, non-string columns and arena capacities retain
their binding limits. JNI verification uses host tables only.

## Reproduction

`./check.sh build` runs with no Rust checkout. `./check.sh replay`,
`./check.sh pages` and `./check.sh entries` isolate the replay, Wasm
and native entry checks. `./check.sh` regenerates the vectors in
scratch, compares them with the committed versions, runs the integrated
suites and verifies the [sweep receipts](oracle/mutations/pins.json).
The [evidence](evidence.json) records the compiler, host, tests and
mutation totals. [The study](research.md) discusses scope and cost.
