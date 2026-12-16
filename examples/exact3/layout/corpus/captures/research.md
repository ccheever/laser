# Capture and browser findings

## Stored and live representations

A tape with field ends distinguishes no fields from one empty field.
That matters when a row ends at its document key. Integer conversion
precedes arity checks even for values beyond the first ten. The renderer
preserves the scrollport on inline boxes while omitting their border
rectangle and scroll extents from the comparison projection. The three
optional rectangle lists use offsets within the same geometry tape.

The adapter formerly appended the full field iterator to one byte
buffer and unwrapped a conversion of its length to u32. It now lends at
most 256 fields and 64 KiB at a time. If a single field exceeds that byte
limit, K resumes between windows with 64-bit byte offsets and a numeric
accumulator. It keeps scanning excess integers to preserve error order.
Rectangle events use five i32 words. Seven bytes plus a separator are
needed to issue another event, so a window of n bytes needs space for
at most 1 + floor(n/8) events including the previous partial rectangle.
The start and end of an error detail always fall on ASCII delimiters
or the field boundary, even if a byte window ends inside a scalar.

The tests compare split fields with the original on widths from 1 to 19
and exercise the 64 KiB adapter with accepted and rejected long lists.
A separate K run consumes 2^32 leading zeros, followed by five comma-zero
pairs. It borrows the same 64 KiB of zeros repeatedly and compares the
result with the equivalent one-zero first field in Rust. This measures
the full K byte count without allocating a contiguous 4 GiB Rust string.

The pinned Unix temporary path operation uses raw path bytes. A trailing
dot component is skipped when locating the filename. A final parent
component has no filename. The probes include unchanged paths, raw 0xff
and a real staged write in the scratch workspace. The OS still performs
the write, rename and removal and supplies the error text.

The JSON reader uses the base 007 pull parser and index. It decodes
escaped keys, honors the last duplicate, checks unknown fields before
the box, and checks array lengths before their contents. An outer pass
indexes all values before typed checks. A per-document gutter diagnostic
can be followed by a fatal message error. Strict capture must still
visit that later document. Computed values use a separate three-level
length tape, with 0xffffffff for a null string. K emits syntax positions
and type diagnostics. Wrong-type string escaping and float formatting
outside the tested grammar remain less well covered than frame errors.

K uses unmodified base 007 for number parsing, Unicode, JSON and SHA-256.
A generation hashes both bodies separated by a zero byte. A stored key
uses the first 16 digest bytes as 32 lowercase hex characters. The shared
helper requires 64. See NOTES.md for the requested guard change. The
local checked reader emits the existing LcCapture shape and a span of 32.
The shared operation imports use LcRequest and LcCompletion without
redeclaring either. The ordered join gives private tests access to local
helpers and lets Pilot, native and Wasm replay the same cases.

## Shared records and host operations

The command cursor retains the shared LcRequest together with set, script
slot, batch offset and count. The reply consumes the outstanding phase.
A failed reply aborts the command. The per-child request separately tracks
its sequence through close and wait. The test visits all 28 set selections,
checks cancellation before writes and crosses the last rotation.

A reply formerly needed a Rust Frames value per measured box before the
host could build a document. K now publishes each box with lc_message_box,
copies its rectangle lists into one document tape and fixes the offsets
through lc_frame_lists. A present list of length zero stays present.
Stored LcCapture rows have increasing seeds. A wrapped rotation queries
them independently of request order. The shared digest guard still
requires a checked local append for the short held-out format.

The sample's first run missed the issue prefix, seal capacity, development
projection and mixed generation error. Direct witnesses now distinguish
all four. Each edited module has a pruned replay unit fingerprint. Earlier
sample records are retained for history only.

## Browser control requests

The control call sites pass either property pairs or grid HTML. The
declaration index uses the published LcProperty arena and shared key
operations. A little-endian name length precedes the two strings so
different splits of the same bytes cannot alias. A duplicate replaces
its payload and still produces one tuple per original occurrence.
The reply uses base_pull and base_unquote. K returns tags, numeric bits
and decoded string spans. Rust converts them to Value. A Value supplied
directly to frame still crosses as JSON via serde_json::to_vec.

One million control responses included 430,567 rejected inputs and
569,433 accepted inputs. The line comparison found 442,200 invalid UTF-8
inputs, 90,902 EOFs and 466,898 successes. The first entry enumeration
missed an indented pub(crate) method. The witness list caught the omission
and the corrected inventory covers 27 entries.

## Generator boundaries

The generator and style writer use different preorder records. K copies
the node and property headers, leaves property payload spans in the
generator tape, then calls the style writer. It lends a separate output
buffer to the hash. Both complete files stay borrowed until the caller
has copied out the held-out spans. No extra Exact3 dependency needed a
local implementation. The group links frames, generator and styles in
manifest order and uses the original scripts as digest inputs.

The initial production Wasm build exceeded the 65,536-byte frame limit.
A separate native probe walked the generator output and measured these
high-water marks across all 19,000 seeds before the bounds changed.

| Quantity | Observed maximum | Reserved |
|---|---:|---:|
| Generator words | 2,285 | 3,072 |
| Transfer words | 1,487 | 2,048 |
| Boxes | 63 | 96 |
| Text bytes | 493 | 1,024 |
| Properties | 172 | 256 |
| HTML bytes | 5,159 | 8,192 |

The native differential reads both sets through those bounds. A generator
change needs another capacity check. Whole file pairs, rendering and JSON
still use contiguous buffers with u32 sizes. Oversized messages and
non-Unix path conventions are outside the evidence.

The private replay needs an index of 24,000 u64 words. This compiler
reported an unknown Arena method for as_mut_slice even after naming a
local view. A fixed array and a 1 MiB test stack worked. The production
join keeps the default stack. Mode annotations also need repeating on
each edited parameter. The lane BLOCKERS.md records both diagnostics.

## Evidence and limits

Of 487 vector records, one holds script bytes for the row cases. The
other 486 become tests and 40 extra checks exercise private boundaries,
state changes and errors. The native oracle compares all pinned rows,
assembly of both files, 952 rotation selections and eleven streams of
one million generated inputs each. These cover stored and windowed fields, browser
frame JSON, digest shape, paired headers, outer messages including strict
mode, computed values, rotation strings, declarations, arbitrary JSON
values and line reads. The streams include repeated
inputs. Synthetic pairs with valid headers check body identity. Real
stored pairs additionally check full parsing. The oracle compares the
original capture response code on raw JSON and includes a negative
control that bypasses the K field parser.

A scripted process peer compares 14 launch, response and termination
traces. A separate command test returns predictable rectangles for each
data-box attribute. It compares all outgoing requests, drift errors on
the pinned data, both writers' 28 synthetic files and the next rotation
against those files. The pinned suites run first against their original data.
Then a separate invocation of the very same adapter test binary runs
the unmodified ignored rotation test. It uses private copies of the 28
synthetic files and the scripted peer. Its 30 requests for 608 documents
equal the suffix of the stock CLI trace byte for byte. The original
private files are restored on success or error. The live tests
still need Chrome 156.0.8078.4 and Ahem. The parity suite reaches only
the shared page code. Neither the command test nor parity establishes
live layout equivalence.

The first mutation witnesses for the inline projection and signed
coordinates passed with their faults present. A text-only frame and
a negative coordinate distinguish those changes. The sampled sweep also
exposed missing boundaries for absolute paths, invalid UTF-8, range
checks, exact response storage, equal geometry, failure to hash, family
names, truncated JSON, signed zero, held-out rows and paired commit.
The gate keeps explicit witnesses for the row faults after the source
changes moved the random sample. One equivalent skip guard survives.
The sample is four changes per file. It cannot establish exhaustive
branch coverage.

## Timing

The optimized 64-box parse and render test alternates the order of
Rust, a second Rust control and the adapter over K. Each process runs
100 warmup rounds and 2,000 measured iterations. It checks every
rendered byte and includes allocation, packing and destruction.
The initial medians were 190.1 ms Rust, 172.9 ms control and 134.0 ms K.
The final nine pairs in bench.json gave 167.4 ms, 161.8 ms and 92.6 ms
respectively. The second and eighth ranks of the paired control ratio
were 0.77 and 1.13. All three final median peak RSS values were
22,806,528 bytes. Process RSS includes the launcher and cannot resolve
the allocation difference. The noise and narrow workload preclude an
integrated speed or memory claim.
