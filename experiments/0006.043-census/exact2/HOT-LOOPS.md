# Frozen exact2 hot loops

[observed] Selection frozen in `frozen-loops.json` before any derivation, at product commit
`c789d844475fdefb1223ad495f445928167cf934`; initial evidence commit `29d035dd`.
No optimization or derivation was attempted. Source paths/lines below are at that product commit.

[observed] Largest first means maximum **exclusive source-attributed CPU share** across the six workloads.
The first 19 exceed 1% exclusive time; the remaining 11 have at least 1% inclusive time.
Thirty is the requested cap, not a claim that all other loops are cold.
`loop-candidates.json` records broader discovery candidates, including candidates rejected on source audit.
For example, `host/web/src/host.rs:595` contains an Option::map error arm beside a hot batch call;
it is not an iteration loop. Iterator collect PCs such as `kernel.rs:280` are included in their source chain.

[observed] Percentages below are **self / inclusive**, each divided by total sampled thread CPU time
for that workload. Self charges the nearest first-party source frame in the physical leaf
(including its inlined std helpers), then only the innermost source loop. Inclusive counts a sample
once if any inline/native stack frame falls in the loop span; nested rows overlap.
Out-of-line dependencies and allocator calls are excluded from loop self but included in inclusive.
This differs from strict innermost-inline function self, also reported in `profiles/*.txt`.
Locations without a usable source line are not assigned speculatively to a loop.

[inferred] Ladder labels describe data-dependence candidates, not certificates or speedup promises.
Rungs use RFC §3.3. A bulk-looking subloop still needs the cancellation/error/allocation contract
and §3.8's work-efficiency test; no current loop has been proved to satisfy the certificate interface.
Trip counts marked below come from input sizes/source structure, not inserted counters;
where a typical per-call distribution was not measured, that is stated instead of invented.


## L01 — Child slot to wire-id map

[observed] `kernel/src/kernel.rs:279–280`; scaling **47.79% / 50.55%**.
[inferred] Elements/trips: u32 arena child slots; usually 0/1 per leaf, N+4 at the scaling row container (N=300/3,000/10,000).
[inferred] Carries: Only the immutable arena and current output position; each child resolves independently.
[inferred] Writes: Appends ViewId/u32 values to a fresh Vec; reads arena local ids.
[inferred] Work scales with: Child elements, plus vector allocation; the 10,004-child case is much larger than normal per-leaf calls.
[inferred] Ladder: **pointwise**. Pointwise map; no cross-child recurrence. Allocation and call frequency still matter.

## L02 — Bracket/parenthesis matching scan

[observed] `apps/markdown/parse/src/inline.rs:435–453`; markdown-corpus **1.33% / 1.37%**; markdown-dense **17.46% / 17.69%**.
[inferred] Elements/trips: u8 bytes of an inline context, often one paragraph; source-line median 72 B in corpus / 14 B in dense, with inline contexts spanning lines.
[inferred] Carries: at, cancellation checkpoint and an input-sized opener stack.
[inferred] Writes: Pushes/pops opener offsets and writes pairs[start] on a close into an input-sized Vec<usize>.
[inferred] Work scales with: Input bytes; separate pairs initialization also costs O(bytes) and is outside this loop span.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: the growing opener stack violates the fixed-width carried-state restriction.

## L03 — Find next inline syntax byte

[observed] `apps/markdown/parse/src/inline.rs:266–269`; markdown-corpus **15.43% / 15.43%**; markdown-dense **5.51% / 5.51%**.
[inferred] Elements/trips: u8 bytes in an ordinary-text chunk, at most 4,096 B; ends at first special ASCII byte.
[inferred] Carries: Current search index / first matching index; no parser stack is touched by the predicate.
[inferred] Writes: Returns Option<usize>; the caller copies the ordinary span into pending text after the search.
[inferred] Work scales with: Bytes inspected before the first match, bounded by the chunk size.
[inferred] Ladder: **small monoid**. Small monoid candidate: first/minimum matching index over independent byte predicates; no proof or schedule attempted.

## L04 — Advance the UAX boundary iterator

[observed] `textflow/src/walker.rs:735–735`; flow **12.13% / 12.13%**.
[inferred] Elements/trips: Unicode chars consumed lazily by next_if; 374 ASCII chars per flow paragraph, about 70 word boundaries across the paragraph.
[inferred] Carries: Peeked boundary/index and the dependency line-break automaton state, not just the current character.
[inferred] Writes: Advances the iterator; no product collection is written by the empty while body.
[inferred] Work scales with: Calls at character positions plus chars consumed while seeking the next emitted UAX boundary.
[inferred] Ladder: **needs transition composition**. Needs transition composition: the dependency is a finite-state scan, not a demonstrated small summary. Its cost/work gate is unknown.

## L05 — Find a CSS style name

[observed] `contract/lower/src/style_names.rs:344–345`; caltrain **10.41% / 14.19%**.
[inferred] Elements/trips: Static (name, provenance, AttrTarget) entries; 1..250 comparisons per lookup, stopping early on a hit; actual average not instrumented.
[inferred] Carries: Current entry/first match; immutable bounded style-name table.
[inferred] Writes: Returns one cloned optional AttrTarget; no table mutation.
[inferred] Work scales with: Entries examined and compared name bytes (table names have fixed finite bounds).
[inferred] Ladder: **small monoid**. Small monoid candidate: first matching table index. This only classifies the lookup, not compiler lowering around it.

## L06 — Reverse emphasis-match table scan

[observed] `apps/markdown/parse/src/inline.rs:493–507`; markdown-corpus **5.36% / 5.45%**; markdown-dense **9.19% / 9.23%**.
[inferred] Elements/trips: Reverse byte indices of an inline context; one iteration per byte, with extra reverse backslash-suffix scans at eligible markers.
[inferred] Carries: Two next-marker offsets and an input-sized output table; cancellation checkpoint checks.
[inferred] Writes: Writes [usize;2] at every pairs[at]; updates the next-marker pair.
[inferred] Work scales with: Bytes plus the nested backslash-suffix scans; initialization is outside the selected span.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped as written: the step contains an unbounded suffix count and cancellation callback; fixed-size next alone is insufficient.

## L07 — Prepare text segments and advances

[observed] `textflow/src/walker.rs:203–300`; flow **7.77% / 56.35%**.
[inferred] Elements/trips: Break offsets/segments; a 374 B, 70-word flow paragraph produces roughly word-scale segments; exact per-call segment histogram not instrumented.
[inferred] Carries: Previous boundary, cached content/atom indices, measured widths, growing atom and segment vectors, and a mutable Measure callback.
[inferred] Writes: Appends Segment and Atom records and updates Prepared metadata; invokes measurement over source ranges.
[inferred] Work scales with: Break opportunities, characters/graphemes measured, and callback cost.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: nested grapheme walks, callback-dependent work and growing cached state are not a loop-free fixed-state step.

## L08 — Tailor Unicode/CSS break opportunities

[observed] `textflow/src/walker.rs:734–760`; flow **4.92% / 25.76%**.
[inferred] Elements/trips: char_indices of the 374-character flow prose; exactly one outer iteration per char.
[inferred] Carries: Two previous chars, UAX lookahead/automaton and optional host-word-boundary cursor.
[inferred] Writes: Emits at most one byte offset per char into result, plus the end-of-text offset.
[inferred] Work scales with: Chars plus lazily consumed UAX/host boundaries.
[inferred] Ladder: **needs transition composition**. Needs transition composition candidate: nonlocal Unicode state is already present; no efficient summary has been established.

## L09 — Collect source line slices

[observed] `apps/markdown/parse/src/lib.rs:165–170`; markdown-corpus **4.80% / 5.11%**.
[inferred] Elements/trips: &str line elements: corpus 38,936; dense document 2,529 per parse.
[inferred] Carries: Line-iterator cursor and cancellation scan; no prior line value is consulted by the collecting body.
[inferred] Writes: Appends one borrowed &str slice to lines; does not copy line contents.
[inferred] Work scales with: Input bytes to find separators and line elements to collect.
[inferred] Ladder: **pointwise**. Pointwise over delimited line elements; byte-separator discovery and cooperative cancellation remain integration obligations.

## L10 — Inline parser dispatch

[observed] `apps/markdown/parse/src/inline.rs:206–274`; markdown-corpus **3.97% / 66.03%**; markdown-dense **4.76% / 86.73%**.
[inferred] Elements/trips: Syntax tokens, ordinary chunks and parent-frame returns within each inline context; not one iteration per byte.
[inferred] Carries: Current Frame plus growing parent stack, pending String, run output and lazy match tables.
[inferred] Writes: Mutates parser position/frames and emits styled Run records and strings.
[inferred] Work scales with: Syntax events, copied text bytes and nested scans, not a fixed byte-step count.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: variable nesting, variable stepping and growing parser state.

## L11 — Reverse backtick-run matcher

[observed] `apps/markdown/parse/src/inline.rs:461–486`; markdown-corpus **3.91% / 4.13%**; markdown-dense **2.72% / 2.88%**.
[inferred] Elements/trips: Byte positions scanned backwards; nested same-backtick runs, then each tick suffix; input-sized next table.
[inferred] Carries: end/start, next[run_length] for all lengths, cancellation checks.
[inferred] Writes: Writes (open_end, closing_run) entries and the variable-length next table.
[inferred] Work scales with: Bytes/ticks plus input-sized initialization outside this span.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: next has input-dependent size and the step contains nested scans/emissions.

## L12 — Choose the next laid-out line

[observed] `textflow/src/walker.rs:329–446`; flow **3.01% / 3.41%**.
[inferred] Elements/trips: Segment records starting at the line cursor; usually a few words per 400 px flow line; up to the remaining paragraph on an oversized word.
[inferred] Carries: Sequential f64 total, visible flag, best/fallback LineRange and current segment/atom.
[inferred] Writes: Returns the chosen LineRange; reads immutable cached advances, with early return and emergency atom walk.
[inferred] Work scales with: Segments/atoms inspected until width or hard break; repeats per laid-out line.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped as written: greedy width decisions, nested emergency paths and ordered floating-point accumulation.

## L13 — Validate/decode canvas records

[observed] `canvas/src/list.rs:349–370`; canvas **2.21% / 10.70%**.
[inferred] Elements/trips: Variable-size encoded records; 7..440 records per gallery cell, 733 across eleven cells, 20,480 B.
[inferred] Carries: Byte offset and count; decoded arity determines the next address; a fallible FnMut callback.
[inferred] Writes: Emits borrowed Record slices through the callback (this run pushes a record Vec); reports malformed-input errors.
[inferred] Work scales with: Record headers/callbacks, not all operand bytes: operands are mostly skipped as slices.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: variable-stride byte discovery and an arbitrary fallible callback are not an established elementwise input stream.

## L14 — Find a quoted link-title delimiter

[observed] `apps/markdown/parse/src/inline.rs:421–421`; markdown-dense **1.64% / 1.64%**.
[inferred] Elements/trips: Bytes/chars of an inline link target, e.g. the generated https://example.com/<word> target; early exit at quote/apostrophe.
[inferred] Carries: First delimiter index only.
[inferred] Writes: Returns an optional index, then the surrounding function trims/slices borrowed text.
[inferred] Work scales with: Target bytes before a delimiter or end.
[inferred] Ladder: **small monoid**. Small monoid candidate: first matching ASCII-delimiter position.

## L15 — Split a Markdown table row into cells

[observed] `apps/markdown/parse/src/lib.rs:490–505`; markdown-corpus **1.62% / 3.13%**.
[inferred] Elements/trips: char_indices of a table row; corpus row lengths vary, with source lines up to 3,246 B; no table rows in the dense-inline fixture.
[inferred] Carries: escaped flag, a growing current-cell String and previously completed cells.
[inferred] Writes: Appends chars to cell and moves complete Strings into cells at unescaped pipes.
[inferred] Work scales with: Row characters and copied bytes.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped as written: the current unfinished cell is unbounded carried state; identifying separators alone would be a different kernel.

## L16 — Detect conditional Japanese starters

[observed] `textflow/src/walker.rs:716–716`; flow **1.43% / 2.98%**.
[inferred] Elements/trips: Unicode chars; 374 all-ASCII chars per measured flow paragraph, normally the entire paragraph since no starter is found.
[inferred] Carries: Only OR/early-exit state; break_property is a read-only classification lookup.
[inferred] Writes: Returns bool; a later branch may allocate a normalized string, outside this predicate loop.
[inferred] Work scales with: Chars inspected until the first CJ starter or end.
[inferred] Ladder: **small monoid**. Small monoid: OR of independent classification predicates; the measured negative case scans the whole paragraph.

## L17 — Tokenize monospace words

[observed] `kernel/src/text.rs:816–835`; caltrain **0.20% / 1.11%**; flow **1.43% / 5.45%**.
[inferred] Elements/trips: Chars in each text run; one run and 374 chars for flow prose; many short numeric runs in scaling.
[inferred] Carries: Growing pending_word glyph-advance Vec, token output and any_text flag.
[inferred] Writes: Pushes glyph advances, moves whole word vectors into Token::Word, emits spaces/breaks.
[inferred] Work scales with: Run characters; output grows with words/glyphs.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: unbounded pending-word state and a variable-size word emission.

## L18 — Find adjacent collapsible whitespace

[observed] `textflow/src/walker.rs:623–623`; flow **1.41% / 1.41%**.
[inferred] Elements/trips: Overlapping two-byte windows in one measured segment; usually a short word/space span, never more than the 374 B paragraph here.
[inferred] Carries: Two neighboring bytes and any/OR state.
[inferred] Writes: Returns bool; no source mutation.
[inferred] Work scales with: Segment bytes inspected until the first matching pair.
[inferred] Ladder: **bounded window**. Bounded window (k=2), followed by boolean OR; this classifies the check, not the later collapse/measurement path.

## L19 — Find the style advance covering a character

[observed] `kernel/src/text.rs:684–684`; flow **1.28% / 1.28%**.
[inferred] Elements/trips: (run_end_byte, f32 advance) entries; usually one entry for the measured single-run flow paragraph.
[inferred] Carries: Search index and fixed character byte offset.
[inferred] Writes: Returns the first matching advance or 0.0; no arithmetic reduction or writes to the source.
[inferred] Work scales with: Style-run entries inspected; repeated per character measured.
[inferred] Ladder: **small monoid**. Small monoid candidate: first matching entry. Trip count one here makes useful bulk scheduling uncertain.

## L20 — Accumulate a Markdown paragraph

[observed] `apps/markdown/parse/src/lib.rs:534–555`; markdown-corpus **0.65% / 8.74%**.
[inferred] Elements/trips: &str source lines in one paragraph, often one or a few; scans stop at blank/structural lines.
[inferred] Carries: Current line index and growing concatenated paragraph String; repeated structural lookahead.
[inferred] Writes: Appends normalized line text/spaces; emits a Block after the selected loop.
[inferred] Work scales with: Lines, copied bytes and table/block lookahead work.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped as written: accumulating variable text plus variable lookahead and cancellation.

## L21 — Build a heading anchor

[observed] `apps/markdown/parse/src/lib.rs:322–328`; markdown-corpus **0.55% / 1.45%**.
[inferred] Elements/trips: Unicode chars in a heading, commonly tens of chars in the engineering corpus; exact heading-length histogram not instrumented.
[inferred] Carries: Output cursor only in the selected loop; Unicode lowercase can emit a short expansion.
[inferred] Writes: Appends lowercase alphanumerics or a dash; drops punctuation. Trimming edge dashes occurs after the loop.
[inferred] Work scales with: Heading chars and emitted bytes.
[inferred] Ladder: **pointwise**. Pointwise bounded-emission character map/filter; final edge trimming lies outside this selected loop.

## L22 — Evaluate and emit node bindings

[observed] `runner/src/instance.rs:956–1131`; caltrain **0.50% / 4.73%**; scaling **0.11% / 5.31%**.
[inferred] Elements/trips: Binding indices for one node; usually one text binding or a small group of styles/props; exact count histogram not instrumented.
[inferred] Carries: Theme tuple/tuning order, dependency cache, prior emitted values, effect/operation vectors and VM evaluation state.
[inferred] Writes: Updates self.last/themed metadata, caches and kernel ops; may evaluate nested expressions and call hooks.
[inferred] Work scales with: Stale/forced bindings and their expression work, rather than just binding count.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: order-sensitive theme changes, caches, dynamic values and nested evaluation.

## L23 — Replay Canvas 2D commands into Vello

[observed] `canvas/vello/src/replay.rs:211–213`; canvas **0.47% / 88.16%**.
[inferred] Elements/trips: Borrowed Record elements: 7..440 per cell / 733 per gallery set.
[inferred] Carries: Paint state, save/clip stacks, current/scratch paths, gradients and image handles persist across records/replays.
[inferred] Writes: Mutates Replayer and Vello scene encoding, potentially appending paths, layers and shadow jobs.
[inferred] Work scales with: Commands plus path geometry/paint work, not just list bytes.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: command order changes all later drawing and carries growing stacks/paths/resources.

## L24 — Test shape bounds against a rectangle

[observed] `textflow/src/geometry.rs:358–361`; flow **0.43% / 5.58%**.
[inferred] Elements/trips: FlowShape elements; the profiled kernel caller passes std::slice::from_ref(shape), so one rectangle per call, many calls across 8/32 exclusions.
[inferred] Carries: Only boolean any state for the measured rectangle variant.
[inferred] Writes: Returns bool from read-only bounds and comparisons.
[inferred] Work scales with: Shapes tested and cost of bounds; arbitrary polygon bounds can have additional vertex work.
[inferred] Ladder: **small monoid**. Small monoid OR for the exercised rectangles/precomputed bounds. No general loop-free claim for arbitrary polygon elements.

## L25 — Reconcile keyed row instances

[observed] `runner/src/instance/region.rs:241–277`; caltrain **0.02% / 4.71%**; scaling **0.34% / 8.76%**.
[inferred] Elements/trips: Keyed row/frame tuples; 300/3,000/10,000 per complete scaling reversal/topology pass.
[inferred] Carries: Old-row ownership slots, accumulated roots-change flag, frame/local slots and growing next rows.
[inferred] Writes: Takes old rows, updates/realizes instances and pushes next rows, notes and operations.
[inferred] Work scales with: Rows, binary key searches and potentially whole row-subtree evaluation/creation.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: ownership transfer and shared nested runtime effects have not been separated into independent records.

## L26 — Pack text into free intervals

[observed] `textflow/src/flow.rs:193–215`; flow **0.32% / 4.53%**.
[inferred] Elements/trips: Available interval/Fragment slots in one line band; the full-width rectangular exclusions usually leave zero or one.
[inferred] Carries: Text cursor, output write index, next greedy LineRange and hard-break state.
[inferred] Writes: Compacts/overwrites out[write], advances the shared text cursor and then truncates the vector.
[inferred] Work scales with: Intervals and segment scans inside next_line; empty bands do not enter this loop.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: one interval consumes the text cursor needed by the next, with width-dependent branching.

## L27 — Expand a numeric/string template

[observed] `num/src/piece.rs:108–125`; scaling **0.31% / 2.58%**.
[inferred] Elements/trips: u8 template bytes; the scaling row text is commonly a single {} hole, other labels are short templates.
[inferred] Carries: at/start and next argument index; a dynamic Piece callback writes to the output String.
[inferred] Writes: Appends literal spans and arbitrary formatted argument text into caller-owned String.
[inferred] Work scales with: Template bytes plus formatted argument output/callback work.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: the selected byte step can emit an unbounded dynamic Piece; the template alone is not the whole work.

## L28 — Dispatch Markdown blocks

[observed] `apps/markdown/parse/src/lib.rs:172–238`; markdown-corpus **0.25% / 88.36%**; markdown-dense **0.02% / 89.16%**.
[inferred] Elements/trips: &str lines after collection: 38,936 corpus / 2,529 dense; block handlers advance by variable numbers of lines.
[inferred] Carries: Current line and growing Document, title, block/run/cell output; nested parser/cancellation context.
[inferred] Writes: Appends Block variants and strings, invokes nested inline parsing and variable lookahead.
[inferred] Work scales with: Lines plus block-specific scans and copied/parsed bytes.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: variable stepping, growing document state and nested block/inline work.

## L29 — Tokenize one Contract line

[observed] `contract/syntax/src/lexer.rs:216–414`; caltrain **0.21% / 2.36%**.
[inferred] Elements/trips: u8 line bytes in Caltrain and imported component Contracts; total root app.contract is 26,086 B; per-line trips skip complete lexemes.
[inferred] Carries: Byte position, nesting depth, indentation/continuation context and growing token output.
[inferred] Writes: Emits Token values/spans, parses strings/numbers/interpolation, updates depth and reports errors.
[inferred] Work scales with: Source bytes and lexemes, with nested scans rather than one constant-cost byte step.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped as written: lexeme-sized steps, nested string/interpolation work and variable token payloads.

## L30 — Lay out successive text bands

[observed] `textflow/src/flow.rs:141–219`; flow **0.21% / 5.67%**.
[inferred] Elements/trips: Vertical bands until text exhausted; prose is 374 B, settled excluded paragraphs are asserted 384 px tall; safety guard is at least 1,024, not the typical trip count.
[inferred] Carries: Shared text cursor, band number, height, interval output and exclusion-dependent skip decisions.
[inferred] Writes: Appends/reverses/compacts Fragment slots and returns completion/height information.
[inferred] Work scales with: Visited bands, silhouette intervals and greedy text fitting; can skip blocked bands.
[inferred] Ladder: **not bulk-shaped**. Not bulk-shaped: each band starts with the preceding band's width-dependent text cursor and geometry decisions.

[observed] `loop-shares.tsv` and `frozen-loops.json` retain all measured workload shares, including those below 1%.
[observed] For L04/L08, the dependency `unicode-linebreak 0.1.5`, `src/lib.rs:89–116`, implements linebreaks as scan((sot,false), ...) over a table-driven u8/bool state. `Cargo.lock` pins that dependency. The finite-state observation does not establish a useful composition operator.
