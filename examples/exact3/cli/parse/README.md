# Parser boundary

The parser takes the manual's typed grammar loan and a list of UTF-8
arguments excluding exact. The line owns a count, absolute starts and
one space-separated text. The first word is always exact. The parser
is synchronous except for file existence. K asks for one stat at a time.
Append a Boolean to the completion history and resume. A short result
loan is private and can be retried with the same history.

| Rust | K | Owner |
|---|---|---|
| Grammar, COMMAND | XcliGrammar, XCLI_COMMAND | Immutable typed input and file name |
| CommandLine::new, token, span, end | xcli_line, xcli_span | Invocation owns text and offsets, diag computes byte and character ranges |
| CommandLine::without, with | xcli_edit_line | K selects retained or replacement words, caller owns fresh bytes |
| nearest, distance | xcli_nearest, xcli_distance | K owns the comparison row, first closest index and threshold |
| refusal, help_fix, unknown_verb | xcli_refusal, xcli_help_fix, xcli_unknown_verb | K owns message and ordered commands |
| parse | xcli_parse | K owns token classification, option consumption, typed arguments, host and target, request or ordered findings |
| ops::target_at, session_unavailable | xcli_target_at, xcli_session_unavailable | Last target index and non-Unix refusal |

The Rust host keeps static string lifetimes, OS paths and the dispatch
pointer. It performs the requested file check. Tests continue to use
the original Rust crate. No shipping change.

## Calling the parser

The two input loans share the manual's little-endian offsets. The
argument list holds a count and offsets to length-prefixed words.
The result of xcli_line holds the word count, the absolute byte start
of each word and the joined text. Token and end ranges both use
xcli_span. The end index is the number of words. xcli_edit_line
accepts an index set to omit and a replacement index. Use 0xffffffff
when nothing is replaced.

Lend at least 11 times the line word count, plus one and three words
per argument spec, in the u32 scratch. Lend a separate distance row
one word longer than the longest compared name in bytes. The parser
returns −1 for a short scratch loan and −2 for a grammar missing the
required help operation. A nonnegative result gives the full byte
requirement. The first u32 is 0 for a request, 1 for findings or 2
for a file check. Read only complete results. The file path is a
length-prefixed UTF-8 string. Resolve it relative to the invocation
directory. Append 1 for a file or 0 otherwise and call again with the
same arguments. Drop all temporary storage on a trap.

Run `./parse/check.sh` from the CLI directory to harvest fresh Rust
answers in scratch, compare them, replay K, build both targets, test
the bridge and run the seeded faults. Use `k` for committed vectors
without Rust, `bench` for timing and `sample` for the Wasm mutation
check. The oracle compiles both private ops bodies verbatim in
scratch, including the normally inactive non-Unix refusal. The Rust
test binary still uses its original platform configuration. The
[research notes](research.md) explain table reuse and its limits.

For automatic mutations use `kmutate parse/line.lsrk --root . --run './parse/check.sh sample' --max 40 --jobs 1`
from the CLI directory and repeat for tokens, output, refusals and
parse. Run `python3 -B parse/oracle/retest.py` with TMPDIR in scratch
to replay the survivors against the expanded vectors.

The Rust interface permits edits to the public fields after construction.
Use xcli_live_line with the full current argv, including the program name.
Use xcli_live_span with the original packed line, the current text, and
the current last word's byte length. The all-ones first index selects
the current text end.
