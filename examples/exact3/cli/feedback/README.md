# CLI feedback

| Rust interface | K entry | Responsibility and lifetime |
|---|---|---|
| redact_text | xcli_redact | Borrow immutable input. Alternate two scratch slices over six passes. Publish output length and two counts only after the last pass. |
| sanitize_repro_url | xcli_repro_url | Return a positive byte count or zero for rejection. |
| compute_exact3_surface_summary | xcli_surface | Borrow the compiler's per-component counts and app metadata. Keep only counts, known targets and a syntax flag. |
| identity functions | xcli_config, xcli_consent, xcli_salt | Choose consent, workspace key and salt operations. The host supplies environment, paths and randomness. |
| session functions and record_cli_exit | xcli_record_cli_exit, xcli_lifecycle, xcli_resume, xcli_file_step | Direct ledger operations during a session and close handles on release. |
| run | xcli_feedback, xcli_note, xcli_feedback_policy | Choose actions, assemble results and control publication. |

The table describes the planned interface. See ../coverage.csv for
implemented rows. Text operations return -1 to retry with more space
and -2 for invalid input. Do not read output after an error. The
oracle uses only the shared fixtures and synthetic inputs.

The workspace key path has an outstanding request word. The host
keeps the two paths until K chooses one. Salt and environment each
borrow two words, with no global cache. All random bytes stay in the
host call or its caller. K reconstructs configuration state for each request. The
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

xcli_config receives file bytes, a key, an optional cohort edit and a
mode or query. Five words per sorted entry point into the text arena.
Malformed files reset the entire map. Effective lookup returns mode,
surface and cohort-presence bits plus a loan of the label. Updates
return the complete pretty JSON. xcli_cfg_write sequences directory,
file and permission effects. The Rust config struct is internal to the
original CLI. Its adapter transfers bytes without a parallel map.

xcli_lifecycle keeps four state words and a timestamp loan. Publish
only after saving metadata. A present invalid session override
suppresses the pointer write even when the ID had to be minted.
xcli_file_step retains a callback result through unlock and closes
temporary files before cleanup. The caller owns the open handles.
xcli_changed borrows a two-word slot per path and an arena for lossy
UTF-8. Retry with larger loans on a negative result.

## Session files

| Rust operations | K entry points | Storage and release |
|---|---|---|
| now_epoch_secs, now_rfc3339, format_utc_rfc3339 | xcli_epoch, xcli_utc | Copy a single host observation and format it into caller space. |
| feedback_root, session_dir, active_pointer_path | xcli_store_name | K supplies each component. The host joins it to an OS path. |
| is_safe_session_id, resolve_or_create_active_session | xcli_sid, xcli_resume | The host retains one pending ID and copies a selected session. |
| begin_session, seal_session | xcli_lifecycle | Persist metadata before changing the pointer. |
| load_session_meta, save_session_meta | xcli_read_record, xcli_write_record | Metadata uses record kind 0 and pretty JSON. |
| read_jsonl, append_single_jsonl | xcli_record_line, xcli_read_record, xcli_write_record | Kinds 1–3 are command, note and acknowledgment. The host copies fields before reusing the buffer. |
| NoteDetail::is_empty | xcli_no_detail | The presence mask distinguishes empty from absent. |
| with_file_lock, write_atomic | xcli_file_step, xcli_temp_name | Keep the handle through callback completion or sync and close. |
| append_cli_telemetry, append_note, append_ack | xcli_store, xcli_seq, xcli_ledger | Keep the lock across all writes. The host performs the requested I/O. |
| local_git_changed_file_count, parse_git_status_porcelain_z | xcli_git_query, xcli_changed | Both commands contribute to the same path set. |
| evaluate_session_audit | xcli_audit, xcli_audit_word | Project receipts, events and counts while the result loan is live. |

The record buffer has a presence mask, fifteen field slots and four
detail slots. Strings and lists hold offsets and lengths in a separate
byte loan. Record type and field number select the primitive type.
The host only projects these into types still needed by the surrounding
Rust CLI. No Serde record decoder or encoder is needed on the session
file path. Serialization of responses outside that path is separate.

## Staging

xcli_stage_step holds a pending observation and a two-bit product
mask. The host borrows the request through URL validation, optional
surface lookup, agent selection, clock and project observations.
xcli_stage_scan updates totals only on success. xcli_stage_payload
borrows sixteen offsets and their length-prefixed fields, builds
canonical JSON and writes the SHA-256 string. On a short destination
discard both outputs and retry. xcli_stage_pretty uses the same
JSON tape for the preview. The Rust adapter still projects the
typed summary, events and surface into JSON and receives a Value.

## Local actions

xcli_feedback_step holds the pending operation and action number.
The host retains at most one live session and evaluation, one staged
payload and its path. K asks for the seal only after the file has
been written. A seal failure does not reverse publication. K also
checks labels and staged file names. xcli_audit_display borrows a
flag byte and two length-prefixed fields per receipt. It returns
text, a notice and a fix title. xcli_stage_file writes the exact
pretty envelope. Copy a successful result before releasing the
scratch loans. The surrounding Rust projects outcomes into CLI types.

## Collector inputs

xcli_endpoint_source and xcli_endpoint select and validate an
endpoint. The literal loopback test operates on bytes. It never
looks up hosts. xcli_diary_url and xcli_header write into separate
caller buffers. xcli_confirm decodes an interactive answer.
xcli_http_result converts a child output buffer into one span and
a status. A negative three indicates a process error with a trimmed
message. The child and its I/O are host operations.

## Submission

xcli_submit sequences send and delete. The caller holds three words
from start through the terminal result. K decides whether to read
a staged record, build, prompt, stage locally, queue, seal or record.
A new submission may seal after publication. A cancellation or
submission of a previous file does not seal the active session.
xcli_receipt_matches selects the first match for the request and
every matching ID after reacquiring the lock. Rust still projects
responses and performs file and process operations.

## Child process

xcli_transport holds the pending request, return status and body
flag. xcli_headers writes the config for stdin. xcli_feedback_argv
writes the program and argument bytes. K selects the file name and
mode, then requests creation, write, flush, spawn, child input, wait
and removal. The host owns each file and process handle until K
requests release or the call returns. The transport oracle shadows
all of those OS operations and never launches a collector client.

## Sent receipts

xcli_sent_step controls reads and updates under the existing file
lock. xcli_sent_read walks one array element at a time using the
same pull cursor. The application owns the unpublished list until
EOF. xcli_sent_write emits pretty JSON in declaration order. On
rejection the adapter still asks Serde to format the exact parse
error with line and column. It cannot use a Rust result as data.

## Incoming data and settings

xcli_incoming validates the staged envelope and borrows the payload
span. A reply instead returns the presence mask and copied fields for
the last values of id and deleteToken. The adapter projects the staged
payload into the CLI Value and asks Serde for parse diagnostics on
rejection. xcli_settings_step sequences consent edits and both endpoint
observations for status. xcli_settings_result writes the response JSON
and human text into separate caller loans. They are published together.

## Outcome projection

xcli_feedback_result accepts three immutable byte slices and a
terminal action. A fixed pattern chooses which bytes to display or
quote. Only the pattern contains field indices. Replacement bytes
are never interpreted. The JSON and text are private until the call
succeeds. A zero JSON length selects a diagnostic.

The Rust integration keeps the original public type declarations
and the diagnostic constructor. It installs adapters directly in
the isolated Cargo tree. Rust handles OS effects and conversions
to the surrounding Request, Value, Outcome, Diagnostic and session
types. The parser provider for Contract components, Serde parse
error wording, and the typed JSON projections are still Rust
dependencies. The feedback test double never contacts a collector.
