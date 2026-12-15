# CLI fix

The invocation owns the input records, their ordered edits and the
completion log. It borrows the original file names and record data for
the whole call. An item keeps both the spelling and the resolved identity.
A completed row retains the first spelling. Edits with the same identity
and different outcomes must remain separate. Preserve record order even
when the input has consequences nested below other records.

| Rust | K | Lifetime and result |
|---|---|---|
| model::File, Reason, Written, Outcome, Asked, Item | xcli_f_item, xcli_f_word | Typed offsets into one read-only invocation loan. The file identity is an OS path. |
| model::Row, rows, Counts, counts | xcli_f_group, xcli_fix_rows | One writable array holds the first item and ordered member indices for each file and outcome. |
| model::without_edits, next, artifacts | xcli_f_remaining, xcli_f_next, xcli_f_artifacts | Keep references to records, commands and applied rows through publication. |
| model::findings, result, text | xcli_f_findings, xcli_f_result, xcli_f_text | Derive the report from decided items. Discard short or failed output. |
| replace::Failure, rename, rehearse, replace | xcli_fix_replace | Own the sibling name and output handle until rename, rehearsal or cleanup. The host performs the requested effect once. |
| file::io_detail, decide | xcli_fix_file | Reject unsuitable metadata before reading. Own the plan and check the current revision again immediately before replacement. |
| run | xcli_fix, xcli_fix_step | Hold the command, records, plans and completed outcomes until a complete result or refusal can be published. |

This is the interface plan. Only the rows supported by evidence in
the coverage ledger count as implemented. The four original test files
remain Rust. All file effects in tests use private scratch directories.
