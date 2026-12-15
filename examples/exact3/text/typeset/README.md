# Paragraph line boundary

| Exact3 text/typeset | K | Owner |
|---|---|---|
| Refusal(pub &'static str) | reason in TypesetParagraph and TypesetCollection | K selects text-indent (1), paragraph preparation (2) or the solver's static name handle (3 and above). |
| ParagraphLines | TypesetParagraph | Reader owns handles for the prepared flow, settings, job, shaper and outstanding operation. |
| ParagraphLines::next_line | typeset_next_line, typeset_reply | K requests a poll, renews credit on Pending and publishes at most one line with the current exclusions. |
| ParagraphLines::rewind | typeset_rewind, typeset_resolved, typeset_started | K retains preparation, resolves indent under the new offer, then replaces the job or stores a sticky refusal. |
| Typesetter, Typesetter::paragraph | typeset_paragraph, typeset_prepared | K requests preparation and translates the response to a job request or refusal. |
| lines | typeset_lines | K requests a paragraph and starts collection. |
| rest | typeset_rest, typeset_collect | K controls reading, slot allocation, growth, ordering, publication and discard. |
| EngineTypesetter<S>(pub Rc<RefCell<S>>), EngineTypesetter::new | typeset_new, typeset_close | The session owns its shaper. Readers borrow it exclusively during requests and surrender their handles on close. |
| law | typeset_law | K validates UTF-8 and checks flow, line, interval, glyph, cluster and coverage invariants in order. It writes the first diagnostic. |

## Boundary

The API uses opaque nonzero u32 handles scoped to a reader. Preserve
the returned state and its handles between calls. Only the K state
machine chooses the next request. A service supplies the existing
exact-text Prepared, job creation and LineJob::next operations, including
the shaper and exclusion callback. The service resolves exact decimal
percentages using exact-layout's private coefficient representation.
K resolves px and binary percentages locally. The Rust integration
adapter keeps those dependencies and their native object lifetimes,
translates typed operands, lends backing storage, and implements Rust
trait calls. No original typeset implementation is linked in that build.

For collections, lend an exclusive slot buffer. On Grow preserve its
prefix and retry with more capacity. The pending handle is already in
the cursor. Publish only on Publish and release all loans on discard or
cancellation. A trap discards unpublished work with unknown charge.

The [projection](oracle/adapter/pack.rs) is the word layout for law.
It preserves both visual order and original source coordinates. Layout
positions use signed raw units, advances use f32 bits, and the high word
of an invalid discretionary byte is retained for diagnostics. Other
portable positions must fit u32. Text is a separate UTF-8 slice. Scratch
needs the maximum of three words per glyph and two per interval on any
one line. Zero succeeds. Positive lengths count required diagnostic bytes,
including when output is short. The two highest u32 values indicate
malformed flow/packet and insufficient scratch respectively.

## Reproduce

```bash
source /Users/ccheever/k-port/lanes/text-small/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/text/typeset"
bash check.sh
bash check.sh bench
```

The script uses a reduced offline Cargo workspace, byte-compares its
inputs, regenerates [vectors](oracle/vectors.bin.gz), and writes
[evidence.json](evidence.json). The recorder runs all 12 fixture bodies.
Opaque line IDs are interned by full Line equality. The [object log](oracle/objects.txt.gz)
retains their values and preparation inputs. The script compares both
archives with the regenerated files byte for byte. A separate
native comparator checks complete returned objects and callback traces.
The integration workspace replaces only the typeset source and runs the
unchanged boundary tests and Core Text adapter and law suites.

The Rust oracle has 583 lines including the Unicode table generator and
allocator probe. The Rust adapter has 309 lines including 89 for the
record projection. The recorder, replay, adapter and scripts earn no
source coverage. The pinned Apple host supplies Clang, llvm-ar, wasm-ld,
Node, Cargo and the reference Rust toolchain. The native test linker
uses the system linker because the installed lld rejects this SDK.
