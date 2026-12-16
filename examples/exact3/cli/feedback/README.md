# CLI feedback

| Rust interface | K entry | Responsibility and lifetime |
|---|---|---|
| redact_text | xcli_redact | Borrow immutable input. Alternate two scratch slices over six passes. Publish output length and two counts only after the last pass. |
| sanitize_repro_url | xcli_repro_url | Return a positive byte count or zero for rejection. |
| compute_exact3_surface_summary | xcli_surface | Borrow the compiler's per-component counts and app metadata. Keep only counts, known targets and a syntax flag. |
| identity functions | xcli_identity | Choose consent, workspace key and salt operations. The host supplies environment, paths and randomness. |
| session functions and record_cli_exit | xcli_record_cli_exit, xcli_session_step | Direct ledger operations during a session and close handles on release. |
| run | xcli_feedback, xcli_feedback_step | Choose actions, assemble results and control publication. |

The table describes the planned interface. See ../coverage.csv for
implemented rows. Text operations return -1 to retry with more space
and -2 for invalid input. Do not read output after an error. The
oracle uses only the shared fixtures and synthetic inputs.

The workspace key path has an outstanding request word. The host
keeps the two paths until K chooses one. Salt and environment each
borrow two words, with no global cache. All random bytes stay in the
host call or its caller. Config load and save remain in Rust. The
digest source is the base snapshot already in catalog/vendor/base.

The session controller borrows three words and a 64-byte session
name. The ledger borrows one removal byte per command including
the candidate. The lock remains held for both writes. K returns
both decimal outputs. The low byte is the ID length and the high
bytes are the persisted counter length.

The private audit tape has four counts, command rows, note references
and acknowledgments followed by strings and error code lists. K borrows
one slot per command plus space for the code set. It owns all ordering,
saturating spans, receipt text and counts. The adapter copies the
eleven-word projections while both the tape and text loan are live.

The exit controller holds one outstanding request. The caller
supplies consent and project observations in order. Only the
append request consumes codes. Each donated diagnostic is a
length followed by UTF-8 bytes. K maps ASCII and collapses adjacent
duplicates, preserving order. Dispatch uses positive action codes,
negative message sizes and zero for insufficient space.

The four authoring actions use xcli_note_plan and xcli_note. A
14-offset input tape borrows the request until the handler returns.
A separate 16-word result borrows the caller's redaction buffers.
The policy entry points xcli_feedback_gate and xcli_feedback_policy
select refusal before staging and decide what happens afterward.
A zero result is invalid. Only xcli_policy_message formats the seven
refusal and local retention reasons.
