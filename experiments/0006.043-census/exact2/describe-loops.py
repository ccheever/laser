#!/usr/bin/env python3
"""Render the already frozen selection; this does not select or change loops."""
import json
from pathlib import Path
P=Path(__file__).resolve().parent
# Source inspection is inference about data dependence, not a proved derivation.
DESCRIPTIONS=[
('Child slot to wire-id map','pointwise',True,
 'u32 arena child slots; usually 0/1 per leaf, N+4 at the scaling row container (N=300/3,000/10,000).',
 'Only the immutable arena and current output position; each child resolves independently.',
 'Appends ViewId/u32 values to a fresh Vec; reads arena local ids.',
 'Child elements, plus vector allocation; the 10,004-child case is much larger than normal per-leaf calls.',
 'Pointwise map; no cross-child recurrence. Allocation and call frequency still matter.'),
('Bracket/parenthesis matching scan','not bulk-shaped',False,
 'u8 bytes of an inline context, often one paragraph; source-line median 72 B in corpus / 14 B in dense, with inline contexts spanning lines.',
 'at, cancellation checkpoint and an input-sized opener stack.',
 'Pushes/pops opener offsets and writes pairs[start] on a close into an input-sized Vec<usize>.',
 'Input bytes; separate pairs initialization also costs O(bytes) and is outside this loop span.',
 'Not bulk-shaped: the growing opener stack violates the fixed-width carried-state restriction.'),
('Find next inline syntax byte','small monoid',True,
 'u8 bytes in an ordinary-text chunk, at most 4,096 B; ends at first special ASCII byte.',
 'Current search index / first matching index; no parser stack is touched by the predicate.',
 'Returns Option<usize>; the caller copies the ordinary span into pending text after the search.',
 'Bytes inspected before the first match, bounded by the chunk size.',
 'Small monoid candidate: first/minimum matching index over independent byte predicates; no proof or schedule attempted.'),
('Advance the UAX boundary iterator','needs transition composition',True,
 'Unicode chars consumed lazily by next_if; 374 ASCII chars per flow paragraph, about 70 word boundaries across the paragraph.',
 'Peeked boundary/index and the dependency line-break automaton state, not just the current character.',
 'Advances the iterator; no product collection is written by the empty while body.',
 'Calls at character positions plus chars consumed while seeking the next emitted UAX boundary.',
 'Needs transition composition: the dependency is a finite-state scan, not a demonstrated small summary. Its cost/work gate is unknown.'),
('Find a CSS style name','small monoid',True,
 'Static (name, provenance, AttrTarget) entries; 1..250 comparisons per lookup, stopping early on a hit; actual average not instrumented.',
 'Current entry/first match; immutable bounded style-name table.',
 'Returns one cloned optional AttrTarget; no table mutation.',
 'Entries examined and compared name bytes (table names have fixed finite bounds).',
 'Small monoid candidate: first matching table index. This only classifies the lookup, not compiler lowering around it.'),
('Reverse emphasis-match table scan','not bulk-shaped',False,
 'Reverse byte indices of an inline context; one iteration per byte, with extra reverse backslash-suffix scans at eligible markers.',
 'Two next-marker offsets and an input-sized output table; cancellation checkpoint checks.',
 'Writes [usize;2] at every pairs[at]; updates the next-marker pair.',
 'Bytes plus the nested backslash-suffix scans; initialization is outside the selected span.',
 'Not bulk-shaped as written: the step contains an unbounded suffix count and cancellation callback; fixed-size next alone is insufficient.'),
('Prepare text segments and advances','not bulk-shaped',False,
 'Break offsets/segments; a 374 B, 70-word flow paragraph produces roughly word-scale segments; exact per-call segment histogram not instrumented.',
 'Previous boundary, cached content/atom indices, measured widths, growing atom and segment vectors, and a mutable Measure callback.',
 'Appends Segment and Atom records and updates Prepared metadata; invokes measurement over source ranges.',
 'Break opportunities, characters/graphemes measured, and callback cost.',
 'Not bulk-shaped: nested grapheme walks, callback-dependent work and growing cached state are not a loop-free fixed-state step.'),
('Tailor Unicode/CSS break opportunities','needs transition composition',True,
 'char_indices of the 374-character flow prose; exactly one outer iteration per char.',
 'Two previous chars, UAX lookahead/automaton and optional host-word-boundary cursor.',
 'Emits at most one byte offset per char into result, plus the end-of-text offset.',
 'Chars plus lazily consumed UAX/host boundaries.',
 'Needs transition composition candidate: nonlocal Unicode state is already present; no efficient summary has been established.'),
('Collect source line slices','pointwise',True,
 '&str line elements: corpus 38,936; dense document 2,529 per parse.',
 'Line-iterator cursor and cancellation scan; no prior line value is consulted by the collecting body.',
 'Appends one borrowed &str slice to lines; does not copy line contents.',
 'Input bytes to find separators and line elements to collect.',
 'Pointwise over delimited line elements; byte-separator discovery and cooperative cancellation remain integration obligations.'),
('Inline parser dispatch','not bulk-shaped',False,
 'Syntax tokens, ordinary chunks and parent-frame returns within each inline context; not one iteration per byte.',
 'Current Frame plus growing parent stack, pending String, run output and lazy match tables.',
 'Mutates parser position/frames and emits styled Run records and strings.',
 'Syntax events, copied text bytes and nested scans, not a fixed byte-step count.',
 'Not bulk-shaped: variable nesting, variable stepping and growing parser state.'),
('Reverse backtick-run matcher','not bulk-shaped',False,
 'Byte positions scanned backwards; nested same-backtick runs, then each tick suffix; input-sized next table.',
 'end/start, next[run_length] for all lengths, cancellation checks.',
 'Writes (open_end, closing_run) entries and the variable-length next table.',
 'Bytes/ticks plus input-sized initialization outside this span.',
 'Not bulk-shaped: next has input-dependent size and the step contains nested scans/emissions.'),
('Choose the next laid-out line','not bulk-shaped',False,
 'Segment records starting at the line cursor; usually a few words per 400 px flow line; up to the remaining paragraph on an oversized word.',
 'Sequential f64 total, visible flag, best/fallback LineRange and current segment/atom.',
 'Returns the chosen LineRange; reads immutable cached advances, with early return and emergency atom walk.',
 'Segments/atoms inspected until width or hard break; repeats per laid-out line.',
 'Not bulk-shaped as written: greedy width decisions, nested emergency paths and ordered floating-point accumulation.'),
('Validate/decode canvas records','not bulk-shaped',False,
 'Variable-size encoded records; 7..440 records per gallery cell, 733 across eleven cells, 20,480 B.',
 'Byte offset and count; decoded arity determines the next address; a fallible FnMut callback.',
 'Emits borrowed Record slices through the callback (this run pushes a record Vec); reports malformed-input errors.',
 'Record headers/callbacks, not all operand bytes: operands are mostly skipped as slices.',
 'Not bulk-shaped: variable-stride byte discovery and an arbitrary fallible callback are not an established elementwise input stream.'),
('Find a quoted link-title delimiter','small monoid',True,
 'Bytes/chars of an inline link target, e.g. the generated https://example.com/<word> target; early exit at quote/apostrophe.',
 'First delimiter index only.',
 'Returns an optional index, then the surrounding function trims/slices borrowed text.',
 'Target bytes before a delimiter or end.',
 'Small monoid candidate: first matching ASCII-delimiter position.'),
('Split a Markdown table row into cells','not bulk-shaped',False,
 'char_indices of a table row; corpus row lengths vary, with source lines up to 3,246 B; no table rows in the dense-inline fixture.',
 'escaped flag, a growing current-cell String and previously completed cells.',
 'Appends chars to cell and moves complete Strings into cells at unescaped pipes.',
 'Row characters and copied bytes.',
 'Not bulk-shaped as written: the current unfinished cell is unbounded carried state; identifying separators alone would be a different kernel.'),
('Detect conditional Japanese starters','small monoid',True,
 'Unicode chars; 374 all-ASCII chars per measured flow paragraph, normally the entire paragraph since no starter is found.',
 'Only OR/early-exit state; break_property is a read-only classification lookup.',
 'Returns bool; a later branch may allocate a normalized string, outside this predicate loop.',
 'Chars inspected until the first CJ starter or end.',
 'Small monoid: OR of independent classification predicates; the measured negative case scans the whole paragraph.'),
('Tokenize monospace words','not bulk-shaped',False,
 'Chars in each text run; one run and 374 chars for flow prose; many short numeric runs in scaling.',
 'Growing pending_word glyph-advance Vec, token output and any_text flag.',
 'Pushes glyph advances, moves whole word vectors into Token::Word, emits spaces/breaks.',
 'Run characters; output grows with words/glyphs.',
 'Not bulk-shaped: unbounded pending-word state and a variable-size word emission.'),
('Find adjacent collapsible whitespace','bounded window',True,
 'Overlapping two-byte windows in one measured segment; usually a short word/space span, never more than the 374 B paragraph here.',
 'Two neighboring bytes and any/OR state.',
 'Returns bool; no source mutation.',
 'Segment bytes inspected until the first matching pair.',
 'Bounded window (k=2), followed by boolean OR; this classifies the check, not the later collapse/measurement path.'),
('Find the style advance covering a character','small monoid',True,
 '(run_end_byte, f32 advance) entries; usually one entry for the measured single-run flow paragraph.',
 'Search index and fixed character byte offset.',
 'Returns the first matching advance or 0.0; no arithmetic reduction or writes to the source.',
 'Style-run entries inspected; repeated per character measured.',
 'Small monoid candidate: first matching entry. Trip count one here makes useful bulk scheduling uncertain.'),
('Accumulate a Markdown paragraph','not bulk-shaped',False,
 '&str source lines in one paragraph, often one or a few; scans stop at blank/structural lines.',
 'Current line index and growing concatenated paragraph String; repeated structural lookahead.',
 'Appends normalized line text/spaces; emits a Block after the selected loop.',
 'Lines, copied bytes and table/block lookahead work.',
 'Not bulk-shaped as written: accumulating variable text plus variable lookahead and cancellation.'),
('Build a heading anchor','pointwise',True,
 'Unicode chars in a heading, commonly tens of chars in the engineering corpus; exact heading-length histogram not instrumented.',
 'Output cursor only in the selected loop; Unicode lowercase can emit a short expansion.',
 'Appends lowercase alphanumerics or a dash; drops punctuation. Trimming edge dashes occurs after the loop.',
 'Heading chars and emitted bytes.',
 'Pointwise bounded-emission character map/filter; final edge trimming lies outside this selected loop.'),
('Evaluate and emit node bindings','not bulk-shaped',False,
 'Binding indices for one node; usually one text binding or a small group of styles/props; exact count histogram not instrumented.',
 'Theme tuple/tuning order, dependency cache, prior emitted values, effect/operation vectors and VM evaluation state.',
 'Updates self.last/themed metadata, caches and kernel ops; may evaluate nested expressions and call hooks.',
 'Stale/forced bindings and their expression work, rather than just binding count.',
 'Not bulk-shaped: order-sensitive theme changes, caches, dynamic values and nested evaluation.'),
('Replay Canvas 2D commands into Vello','not bulk-shaped',False,
 'Borrowed Record elements: 7..440 per cell / 733 per gallery set.',
 'Paint state, save/clip stacks, current/scratch paths, gradients and image handles persist across records/replays.',
 'Mutates Replayer and Vello scene encoding, potentially appending paths, layers and shadow jobs.',
 'Commands plus path geometry/paint work, not just list bytes.',
 'Not bulk-shaped: command order changes all later drawing and carries growing stacks/paths/resources.'),
('Test shape bounds against a rectangle','small monoid',True,
 'FlowShape elements; the profiled kernel caller passes std::slice::from_ref(shape), so one rectangle per call, many calls across 8/32 exclusions.',
 'Only boolean any state for the measured rectangle variant.',
 'Returns bool from read-only bounds and comparisons.',
 'Shapes tested and cost of bounds; arbitrary polygon bounds can have additional vertex work.',
 'Small monoid OR for the exercised rectangles/precomputed bounds. No general loop-free claim for arbitrary polygon elements.'),
('Reconcile keyed row instances','not bulk-shaped',False,
 'Keyed row/frame tuples; 300/3,000/10,000 per complete scaling reversal/topology pass.',
 'Old-row ownership slots, accumulated roots-change flag, frame/local slots and growing next rows.',
 'Takes old rows, updates/realizes instances and pushes next rows, notes and operations.',
 'Rows, binary key searches and potentially whole row-subtree evaluation/creation.',
 'Not bulk-shaped: ownership transfer and shared nested runtime effects have not been separated into independent records.'),
('Pack text into free intervals','not bulk-shaped',False,
 'Available interval/Fragment slots in one line band; the full-width rectangular exclusions usually leave zero or one.',
 'Text cursor, output write index, next greedy LineRange and hard-break state.',
 'Compacts/overwrites out[write], advances the shared text cursor and then truncates the vector.',
 'Intervals and segment scans inside next_line; empty bands do not enter this loop.',
 'Not bulk-shaped: one interval consumes the text cursor needed by the next, with width-dependent branching.'),
('Expand a numeric/string template','not bulk-shaped',False,
 'u8 template bytes; the scaling row text is commonly a single {} hole, other labels are short templates.',
 'at/start and next argument index; a dynamic Piece callback writes to the output String.',
 'Appends literal spans and arbitrary formatted argument text into caller-owned String.',
 'Template bytes plus formatted argument output/callback work.',
 'Not bulk-shaped: the selected byte step can emit an unbounded dynamic Piece; the template alone is not the whole work.'),
('Dispatch Markdown blocks','not bulk-shaped',False,
 '&str lines after collection: 38,936 corpus / 2,529 dense; block handlers advance by variable numbers of lines.',
 'Current line and growing Document, title, block/run/cell output; nested parser/cancellation context.',
 'Appends Block variants and strings, invokes nested inline parsing and variable lookahead.',
 'Lines plus block-specific scans and copied/parsed bytes.',
 'Not bulk-shaped: variable stepping, growing document state and nested block/inline work.'),
('Tokenize one Contract line','not bulk-shaped',False,
 'u8 line bytes in Caltrain and imported component Contracts; total root app.contract is 26,086 B; per-line trips skip complete lexemes.',
 'Byte position, nesting depth, indentation/continuation context and growing token output.',
 'Emits Token values/spans, parses strings/numbers/interpolation, updates depth and reports errors.',
 'Source bytes and lexemes, with nested scans rather than one constant-cost byte step.',
 'Not bulk-shaped as written: lexeme-sized steps, nested string/interpolation work and variable token payloads.'),
('Lay out successive text bands','not bulk-shaped',False,
 'Vertical bands until text exhausted; prose is 374 B, settled excluded paragraphs are asserted 384 px tall; safety guard is at least 1,024, not the typical trip count.',
 'Shared text cursor, band number, height, interval output and exclusion-dependent skip decisions.',
 'Appends/reverses/compacts Fragment slots and returns completion/height information.',
 'Visited bands, silhouette intervals and greedy text fitting; can skip blocked bands.',
 'Not bulk-shaped: each band starts with the preceding band\'s width-dependent text cursor and geometry decisions.'),
]

def main():
    frozen=json.loads((P/'frozen-loops.json').read_text());loops=frozen['loops'];assert len(loops)==len(DESCRIPTIONS)==30
    header='''# Frozen exact2 hot loops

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

'''
    lines=[header];classes={};tsv=['loop\tworkload\tself_percent\tinclusive_percent']
    for c,d in zip(loops,DESCRIPTIONS):
        title,klass,bulk,trip,state,writes,scale,reason=d;classes[c['id']]={'class':klass,'bulk_looking':bulk}
        vals=[]
        for name,w in c['workloads'].items():
            tsv.append(f"{c['id']}\t{name}\t{w['self_pct']:.6f}\t{w['inclusive_pct']:.6f}")
            if w['inclusive_pct']>=1 or w['self_pct']>=1: vals.append(f"{name} **{w['self_pct']:.2f}% / {w['inclusive_pct']:.2f}%**")
        lines += [f"## {c['id']} — {title}", '',f"[observed] `{c['file']}:{c['start']}–{c['end']}`; "+'; '.join(vals)+'.',
                  f'[inferred] Elements/trips: {trip}',f'[inferred] Carries: {state}',f'[inferred] Writes: {writes}',f'[inferred] Work scales with: {scale}',f'[inferred] Ladder: **{klass}**. {reason}','']
    lines += ['[observed] `loop-shares.tsv` and `frozen-loops.json` retain all measured workload shares, including those below 1%.',
              '[observed] For L04/L08, the dependency `unicode-linebreak 0.1.5`, `src/lib.rs:89–116`, implements linebreaks as scan((sot,false), ...) over a table-driven u8/bool state. `Cargo.lock` pins that dependency. The finite-state observation does not establish a useful composition operator.','']
    (P/'HOT-LOOPS.md').write_text('\n'.join(lines))
    (P/'classifications.json').write_text(json.dumps(classes,indent=2)+'\n')
    (P/'loop-shares.tsv').write_text('\n'.join(tsv)+'\n')

if __name__=='__main__':main()
