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
