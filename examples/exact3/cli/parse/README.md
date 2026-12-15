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
