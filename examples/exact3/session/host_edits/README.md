# Host style edits and inverses

This group covers the two private modules of exact-session listed in
[coverage.csv](coverage.csv). The table describes the intended interface.
Coverage records which parts actually run. All offsets count UTF-8 bytes.
Journal points count accepted entries. Optional edit references start at
one, so the first edit is distinct from an empty history.

| Rust item | K interface | Owner and lifetime |
|---|---|---|
| Running::edit_style, style_selection | ses_host_style, ses_host_select | Running borrows the held selection until revalidation. Charge a send only after the target is known. |
| Held::styled | ses_host_offer, ses_host_reply | One offer holds the checked edit, permit and writer until acceptance, drop or recovery. Held publishes one journal entry. |
| Held::shift_selection | ses_host_shift | Held retains changed identities or loss of selection only after journal growth. The sources group maps each caller. |
| protocol_refusal, protocol_error, edit_refused | ses_host_protocol, ses_host_refusal | The call owns diagnostic bytes through conversion into the reply. Preserve prior revisions on failure. |
| AcceptedEdit (point, id, source, head, previous), saved | SesAcceptedEdit, ses_host_saved, ses_host_head | Held owns rows, ID and splice bytes up to truncation or close. A previous link skips intervening inverses. |
| UndoEdit::Splice, Barrier, SavedSplice (splice, undid, argument), new, style, argument, design | ses_host_splice, ses_host_design | The offer owns before and written ranges, file, digest, inverse index and argument mark. Transfer only on commit. An external design inserts a barrier. |
| argument_splice | ses_host_argument | Replay borrows the first matching argument splice for one journal point. |
| Running::undo, undo_with, Held::undo | ses_host_undo, ses_host_inverse, ses_host_reply | One operation checks host and expected ID before reading the source. It owns the inverse through the commit decision. Wake waits only on journal growth. |
| InverseInputs::journal, file, UndoInputs | ses_host_undo requests | The host performs one file read and one indexed journal read for a valid inverse. |
| source_moved, nothing_to_undo | ses_host_refusal | Retain recovery detail with the first refusal until projection. |

The [session plan](../PLAN.md) defines the shared types and publication
rules. The carrier, source compiler, writer, host journal and response
envelope have separate owners. The group check uses scratch copies of
the pinned Rust tree and leaves both reference test files unchanged.
