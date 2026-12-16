# Paragraph line boundary

| Exact3 text/typeset | K | Owner |
|---|---|---|
| Refusal(pub &'static str) | reason in TypesetParagraph and TypesetCollection | K selects text-indent (1), paragraph preparation (2) or the solver's static name handle (3 and above). |
| ParagraphLines | TypesetParagraph | Reader owns handles for the prepared flow, settings, job, shaper and outstanding operation. |
| ParagraphLines::next_line | typeset_next_line, typeset_reply | K requests a poll, renews credit on Pending and publishes at most one line with the current exclusions. |
| ParagraphLines::rewind | typeset_offer, typeset_rewind, typeset_resolved, typeset_started | K retains preparation, resolves indent under the new offer, then replaces the job or stores a sticky refusal. |
| Typesetter, Typesetter::paragraph | typeset_paragraph, typeset_prepared | K requests preparation and translates the response to a job request or refusal. |
| lines | typeset_lines | K requests a paragraph and starts collection. |
| rest | typeset_rest, typeset_receive, typeset_stored, typeset_collect | K controls reading, slot allocation, growth, ordering, publication and discard. |
| EngineTypesetter<S>(pub Rc<RefCell<S>>), EngineTypesetter::new | typeset_new, typeset_close | The session owns its shaper. Readers borrow it exclusively during requests and surrender their handles on close. |
| law | typeset_law | K validates UTF-8 and checks flow, line, interval, glyph, cluster and coverage invariants in order. It writes the first diagnostic. |

## Partial source coverage

K owns the default-indent test, the read and collection cursors and
the decision to store, publish or discard. Rust still owns the public
Rc<RefCell<S>>, the open traits, foreign object lifetimes and the final
Vec<Line>. It projects the LengthValue variants, static refusal names
and Flow fields and calls exact-layout for exact authored percentages.
The service loop executes requests from K, including dynamically chosen
ParagraphLines::next_line and LineJob::next. The source stays partial
at rung 2. The boundary tests have separate integration evidence.

The shared public records live in types.lsrk. Consumers import each
name directly. The build joins private helper bodies and combines their
imports, then compiles the record module as a sibling. The adapter
uses the Rust bindings generated from those declarations.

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

For collections, a K caller can lend an exclusive slot buffer. On Grow preserve its
prefix and retry with more capacity. The pending handle is already in
the cursor. Publish only on Publish and release all loans on discard or
cancellation. The Rust sink uses the same cursor with a single pending
loan. It appends only on Store and acknowledges that write. It no
longer builds a bank of objects and a second list of indices. Counts
and buffer lengths fit u32. A trap discards unpublished work with unknown charge.

The [projection](oracle/adapter/pack.rs) is the word layout for law.
It preserves both visual order and original source coordinates. Layout
positions use signed raw units and advances use f32 bits. A discretionary
byte has its own high word. For other wide line, glyph and interval
positions, bit 1 of the first word indicates a second plane containing the
upper 32 bits at matching offsets. Flow coordinates and buffer lengths
are checked against the u32 slice ABI. Absent styles have a sentinel that
matters only where leading or trailing whitespace needs a mode.

Text is a separate UTF-8 slice. Scratch needs three words per glyph or
interval, whichever is larger on any one line. The third word breaks
ties during heapsort, then records cluster coverage. Zero succeeds.
Positive lengths count required diagnostic bytes, including when output
is short. The two highest u32 values indicate malformed flow or packet
and insufficient scratch respectively. A missing style at a required
lookup returns 0xfffffffd. With scratch available, work[0] identifies
the cell. The adapter indexes its style to reproduce the Rust bounds
panic. The recorder and K replay distinguish this outcome from error text.

## Reproduce

Set LASER and LASER_LEAN_CHECK to the executables, CARGO_TARGET_DIR and
LASER_CACHE_DIR to writable build directories, and RUST_TREE to the
reference checkout. Use absolute paths. Invoke from here or specify the
script's path from another directory. The K-only command uses committed K
and needs no Rust tree or Cargo.

```bash
bash check.sh k-only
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
unchanged boundary tests. It runs the two Core Text suites on Apple
targets. Other targets list both as not run and exclude them from totals.

The escape table comes from rustc 1.100.1 (Unicode 18.0.0). The check
prints the actual host compiler, compares its full table on the pin and
reports any divergence on another toolchain. Seven pinned diagnostics
always run, including the six audit characters. Executable hashes and
source hashes identify the inputs even for unversioned copies. Optional
EXACT3_PIN and K_PIN are recorded as declarations. LASER_PIN is a fallback.

The native generator compares one million distinct paragraphs, their
rewinds and edited laws. It checks advance and offset bits on returned
glyphs. The separate offer probe compares 400 raw outcomes including
signed zero, infinities, NaN and subnormals for px and percent. A test
copy of the bindings traces the K calls. Substituting stock lines returns
the same objects and must fail the trace. The production bindings and
the integrated tests run without instrumentation.

The clean base 007 snapshot contributes base_scalar and base_emit to
the production join. Two standalone base regressions run in a second
test entry on all four backends.

There are 1,119 lines of Rust oracle code and 361 lines of Rust adapter,
including the record projection. They earn no source coverage. The
checks use Clang, a Wasm linker, Node, Python and the offline Cargo cache.
Darwin uses llvm-ar and the SDK linker.
