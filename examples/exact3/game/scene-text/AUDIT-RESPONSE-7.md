# Scene-text audit follow-up on Update 7

The second review reproduced a lexer panic and four further gaps.
The [previous response](AUDIT-RESPONSE-6.md) describes the earlier
Unicode mutation and the substitution of an answer after a K call.

## F1. Checkout drift

The old gate failed on the first unequal sibling. The reviewer encountered
asset-bake/disk.lsrk first. My directory walk reached core/content/authoring.lsrk
first. I refreshed those two files and core/content/{content,look_rows}.lsrk
from integration revision aa4e82d684. The gate compares every vendored game
file against its sibling. It compares all seven vendored base files against
the newest published snapshot and records file digests. The matching
snapshot here is 007. The vendor changes left the selected declarations
unchanged. The lexer and grammar work changed the joined source.

## F2. Large lexer results

I committed [three run-length vectors](oracle/lex_limits.tsv) before
changing the adapter. I observed the following results with the old
binding calls. The Rust column comes from running the original lexer
on the full input, including the tab run.

| Byte repeated | Bytes | Rust tokens | Rust faults | Old adapter |
|---|---:|---:|---:|---|
| a | 536,870,895 | 1 | 1 | matched |
| a | 536,870,896 | 1 | 1 | OverflowTrap panic |
| tab | 33,554,416 | 1 | 33,554,416 | OverflowTrap panic |

The first request now saturates at the maximum u32. The final doubling
can reach that same maximum. A refusal leaves the retry loop without
unwrapping the binding error. The first vector requests 4,294,967,288
bytes in a single loan. The second crosses the old initial-size limit,
and the third crosses the old growth limit. Both a single call with
retries and the production paged path now match the Rust results.
[The check](oracle/lex_limits.rs) compares the End tag, position and
byte span, every fault position and the complete fault value. It runs
the reference and each adapter mode in separate processes to bound
peak memory. The tab vector still requires space for millions of faults.

For long files K now chooses page boundaries and retains the nesting,
indentation, line, column and previous token in a cursor. It asks for
more lookahead when the end of a borrowed window could affect a token.
The adapter resubmits an uncommitted loan, adds the byte base to spans
and discards intermediate End markers. The million generated lexer
inputs also run with page goals from one to thirteen bytes.

A separate parser check caps a conservative ten-word reservation per
token. When the maximum is lent, the parser checks each five-word
write instead of refusing solely on the upper bound. Tests use short
loans and synthetic counts around 429,496,729 tokens. I did not allocate
that many tokens. These are bounded interfaces. A single indivisible
lexeme with its lookahead and encoded result must fit the respective
u32 windows. The parser's pool, rows and edit offsets also have u32
bounds. There is no end-to-end claim for arbitrary multi-GiB scenes.

## F3. Generated edits

[The seeded generator](oracle/edit_generated.rs) invokes the Rust splice
and the integrated draft edit driver on the same files, path, replacement
and seed. Each comparison covers the complete success or refusal and
prints the failing round and input on a mismatch. It reaches st_edit_next,
st_locate and st_splice. The validated rewrite callback is outside this
draft generator. The unmodified rewrite tests still run at integration.

## F4. Runtime witnesses

[The supplemental module](oracle/adapter/private_cases.rs) exercises
identifiers, quoted and colour defaults, and a long UTF-8 string across
a page. The harness temporarily appends the module to the disposable
crate, first on Rust and then on the integrated implementation. It
restores the file after each run. Supplemental cases receive no credit
toward the unmodified suite. The trace must show all three bindings.
The check separately blocks each entry and replaces a successful
answer. A passing witness in either condition fails the gate.

## F5. Measurement under load

The stock checker_bars thresholds remain 50 ms and 150 ms. The runner
can repeat the ignored release command twice after a timing-only
failure. It requires the exact assertion, both measurements, the named
panic and a single failed test. Build errors, other assertions, mixed
failures and a third miss are terminal. Each attempt keeps its process
exit, raw bars, load and log name in [the receipt](oracle/measurements.json).
Machine contention can still cause three misses.

## Additional mutations

I sampled 40 changes per module in lex, grammar and edit with seed 7.
[Inputs and hashes](oracle/samples-7/inputs.json) identify the
pre-follow-up code, scripts and saved answers. The TSVs record initial
outcomes. These results are historical. The directed check records
the current hashes separately.

| File | Refused initially | Survived | Timed out |
|---|---:|---:|---:|
| [lex](oracle/samples-7/lex.tsv) | 38 | 2 | 0 |
| [grammar](oracle/samples-7/grammar.tsv) | 37 | 3 | 0 |
| [edit](oracle/samples-7/edit.tsv) | 38 | 2 | 0 |

Each changed program that still passed was checked as follows.

* Lex line 47 changed a negative result check to include zero. The
  formatter cannot return zero after the position and prefix have
  advanced the offset. See [the equivalence](mutation-survivors.tsv).
* Lex line 59 accepted a failed backtick write after the position.
  test_st_fault_short_writes checks every short length for all seven
  reasons and both invalid scalar formats, plus exact fit.
* Grammar lines 72 and 186 rejected a header followed directly by End
  and treated a string containing a keyword as a word. Line 291 let
  a closing row run out of space without returning a refusal.
  test_st_grammar_rows exercises these three paths. The parser loop
  is factored so a tiny buffer reaches the actual write limit.
* Edit line 105 read a nonexistent row on an empty three-word tape.
  The exact change now traps in the isolated sample runner. Line 258
  refused an empty name even though its offsets were ordered.
  test_st_empty_edits checks both and a reversed range.

The current directed run includes the five new result mismatches. The
empty-tape bounds trap is tested in isolation because the paired driver
requires a normal return from every clone. It treats a trap as an error
in the run. The stock three-arm replay also exercises the empty tape.

## Verification at 4b59ac8dd4

I ran the entire check from a fresh git archive containing the crate,
base snapshots and required siblings with the Update 7 compiler on
macOS arm64. Separate clean runs built without RUST_TREE and regenerated
the 19 hex files byte for byte. The [receipt](evidence.json) records
15 million generated inputs, 10,135 saved records, 94 three-arm tests,
903 Wasm paths, 82 directed changes and all 92 blocked and 92 substituted
answers. The Rust and mixed suites each passed 211 cases. Lantern Isle
passed 11. The two ignored measurements passed on their first release
run. The 10,000-entity median was 27.835458 ms.

A [separate large-file comparison](oracle/limits/over4g.py) placed the
last word at byte 4,294,967,296. Both implementations returned the same
three token records and no faults. This stresses offsets across pages.
See [research.md](research.md#update-7) for the memory cost and limits.
