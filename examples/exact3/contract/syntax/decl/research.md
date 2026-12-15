# Declaration grammar study

## Scope and representation

The nine owned modules total 2,786 Rust lines. They cover declarations and sections inside the parser. Other groups own tokenization, the cursor, concrete trees, expression and statement parsing, views, and the final public tree. The lead supplies snapshot 004 of base and the frozen syntax records. There was no missing external crate or exact-motion operation in this group.

The parser keeps partially built rows private. A last pointer plus circular next links gives constant-time append to arbitrary sibling lists. A nested type doubles as its own parsing frame until its child is complete. A route row carries both its public parent index and a temporary parent handle. The parser walks indentation iteratively and never counts a redirect toward a route index. It can preserve the original token spans while normalizing typed path fragments into a separate range. Signed property numbers carry the final float bits. List bounds use the authored decimal spelling, so accepting the u32 maximum does not admit a rounded or fractional value.

Refusal changes observable state. Name locations recorded before an error, extents, edits, hidden names and the position after a failed member can all affect later diagnostics. The parser emits those effects separately from the result handle. A component requests one child at a time. On a recoverable failure K chooses the next peer line at the original depth and can restrict the hidden name to the component's last authored line. A members splice disables that restriction.

## Experiments and corrections

The first comparison reported `AssertionError: 65` on 288 sources. It compared partial files as well as accepted ones. Success-only name publication in the adapter lost locations on refused declarations. K now records them at the grammar step that consumes each name. The same 288 inputs then agreed. The seven-body adapter passed all integrated tests even before this comparison exposed the bug.

The whole-suite capture logged 15,141 calls to the Rust parser constructor on 4,168 distinct byte strings. Six failed the first differential with `syntax-expected` and the missing-key suggestion. An indentation token shared the collection keyword's position. The host now resolves an authored span to an authored token, excluding structural tokens. The full comparison passed with the six failures retained. This check compares the Rust library to the K library through the adapter. The test-capture copy only records inputs. It does not supply expected answers.

Early mutations survived when tests always gave a parser generous output storage. The Wasm runner now retries every smaller row loan down to eleven words and a one-byte-short message loan for each diagnostic. It checks status and a digest of the affected words. Missing names and refusals following a redirect or provision also gained dedicated cases. Removing the redundant diagnostic tail check is recorded in mutation-survivors.tsv.

The first semantic run reported `Semantic mutations refused 32 of 34`. Changing the hidden name passed to the recovery request did not change the final row after a reply had arrived. The other surviving mutation changed the second key in a composite expression. The focused set had not reached that branch with a valid declaration. Both experiments show why final success, private structure and the outgoing child requests are separate observations.

## Measurement

The first slice measured 200,000 successful newline and indent lookaheads per arm. Eight paired rounds alternated which arm ran first. Median elapsed time was 11.11 ms for Rust and 18.04 ms for native K through the generated ABI. Four Rust token records occupied 256 bytes and the packed K records occupied 176 bytes. These figures exclude backing text and any heap allocation. They describe this microbenchmark only. See oracle/baseline.txt for all samples. The shared machine was busy, and neither peak process memory nor end-to-end parsing speed follows from these numbers.

On the audited join the same eight rounds gave medians of 8.56 ms for Rust and 28.11 ms for K. The exported K lookahead validates both byte loans. The packed token sizes were unchanged. The Rust benchmark reuses a parser while the K ABI initializes a fresh cursor. The comparison includes that difference. See oracle/benchmark.txt.

## Limits

The adapter packs a token suffix for a parser call. Re-entering with an additional child reply revisits earlier decisions. Both costs can grow quadratically across a large file. The child itself runs once. A common document store and typed child calls would let the integrated K driver remove these copies. The standalone parser expects trusted lexer offsets and correctly typed child payloads. Runtime bounds checks remain on sites the verifier cannot prove. Flat shared record imports do not replace the required production join because the cursor has booleans and token records have nested fields. No shared declaration was copied.

The full-corpus projection includes the ordered declaration results, source locations, errors, hidden names and partial file. Focused traces add private rows and messages. The private representation is captured from K only after checking the public projection against Rust. A shared error in the host projection and the consuming fixture could survive. Mutations test particular choices. They do not prove all program paths or exhaustive input coverage. The integrated run measures the group adapter with sibling Rust productions, without making a claim about a combined all-K crate.

The revised trace records each request before the child executes. The replay now observes the operation, position and operand even if the child later succeeds. The test corpus supplies a two-field `Product` collection and a repeated view that reads it. Both previously accepted changes now fail the comparison. The semantic harness builds one independent export per mutation, sharing the unchanged functions and cloning the affected function and its callers. It requires a value mismatch from each export. A crash or failure to compile is insufficient.

The private clause probe uses a scratch copy of the Rust parser with an extra observation function. It compares three-token classes relative to the queried word, including EOF and same-length mismatches, and checks position, match and continuation. The initial generator stopped at `syntax-bad-dedent`. Using the recovering lexer preserved those token windows. The first instrumentation build also required documentation under `deny(missing_docs)`. The first K component build emitted `LSR1003` on two simultaneous reads and edits of the cursor. Saving the scalar position first fixed it. The adapter initially returned an optional refinement from one branch where unit was required. Discarding that sibling return fixed Rust `E0308`.

The earlier 830-test run completed its tests during the switch to a larger trace set. The evidence script correctly refused the mismatched capacity digest with `AssertionError`. Rechecking that run against its committed snapshot gave 830 three-arm checks, 18 rejected mutations and 168 integrated passes. The final evidence is generated independently from a fresh build of the expanded set.

## Before the audit

The group check regenerated all 4,168 distinct harvested inputs and 461 focused answers. All 2,100 focused calls, 98 clause windows and 75,643 short-loan checks passed on Wasm. The three-arm runner passed 2,103 tests. All 18 file mutations and 34 targeted mutations failed the comparisons. The unchanged syntax suite passed 167 tests. The dependent contract-validate suite passed its regression test. The separate 80-source syntax join resolved 362 calls and passed the compiler check with zero diagnostics.

## Independent audit preparation

The original check used a helper that searched fixed Cargo output directories. It now resolves rlibs and dependency directories from the build messages. An isolated run writes evidence beside the logs and leaves the source checkout alone. The Rust suite counts come from separate package logs. The check compares the syntax count with the capture run on the same host. The direction table is a Rust constant projected from K. Every parser decision is evaluated during the call, including the collection queries. There is no serialization or host service in these nine parser files.

A direct generator exposed a difference outside normal file dispatch. When it truncated the property keyword, the original private method aborted at `parser/properties.rs:9:13` with `internal error: entered unreachable code`. K had reported a missing name. Missing or unknown keywords now produce an explicit panic refusal in K. The host restores the Rust panic. Empty input, a number and an unknown identifier are compared in separate processes. The other generated property inputs include the keyword guaranteed by file dispatch.

The first observer build failed with `E0277` because `Edit` lacks Debug. The scratch observer projects the start, end and replacement text. The new input-precedence test initially reported `LSR1003` on token storage borrowed for an empty response. A separate empty loan resolved it. Tests cover malformed headers, exhaustion before validation, UTF-8 before dispatch, offsets at and beyond the text end, positive decimal boundaries, stale replies and a maximum u32 length followed by the first nonrepresentable count. The length test invokes the conversion directly without allocating four gigabytes.

Generated method tests compare the results of private Rust methods using the same recovering lexer in both copies. They also compare positions, errors, ordered side effects, recovered and hidden names and migration edits. The grammar uses identifier and literal variations, valid and partial clauses, typed paths, nesting, empty fields, controls, line endings and numeric limits. Invalid byte strings are compared separately against Rust UTF-8 validation since the grammar consumes Rust strings. Neither a test-only skip switch nor the trace writer is present during the integrated Cargo run.
