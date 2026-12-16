# Selection group

Run `./check.sh` with the environment described in [PORTING](../../PORTING.md).
The [group plan](../PLAN.md) fixes the integration boundary. This table is
the intended interface. [Coverage](coverage.csv) records what actually runs.

| Rust item in session/src | K operation or state | Ownership and release |
| --- | --- | --- |
| selection.rs History, Edit, push | SesSelection and ses_select_history | One resident owns the ordered edits, identity references, graph and plan until truncation. Host supplies immutable identity projections. |
| History::len, truncate, current | ses_select_len, ses_select_truncate, ses_select_current | The active prefix alone is readable. Drop retired payloads before reusing a rank. |
| History::before, includes, checkpoint | ses_select_before, ses_select_includes, ses_select_checkpoint | Pure reads of a prefix at the journal and between-turn cursors. API formats the checkpoint. |
| State::locate_mounted | ses_select_locate | Validate the revision before resolving the column against borrowed sources. |
| State::style_selection | ses_select_style | Keep one revalidated site and held identity through the edit. |
| State::show | ses_select_show | Text and current selection share the same read. Absorb after targeted access even on refusal. |
| State::select, shifted_selection | ses_select_query, ses_select_shift | Only a new target or clearing a held selection appends. Current reads apply later shifts on a copy. |
| State::mounted_identity, enclosing_callers, authored | ses_select_identity | Borrow one source graph. Resolve all caller identities or publish no chain. |
| State::selected_node, count_selection_work | ses_select_node | Temporary site and ancestry sets belong to a scan of one scene. Report consumed rows. |
| State::held_use, caller_place | ses_select_use, ses_select_ancestor | A fast path requires the same graph, plan and use location. Rebinding requires a unique use and a complete matching ancestry. |
| State::read_selected | ses_select_read | Guard presentation, revision and membership before inspection or trace. |
| State::published_site, site_of | ses_select_site | Borrow engine site and source table through lookup. Absorb after publication lookup. |
| state/style.rs State::source_at | ses_style_replay | One scratch image per prefix. Refusal discards the candidate. Editing owns declaration compilation. |
| State::set_style | ses_state_style | Stage before rebuild. Commit the tracked preimage, journal and shift only after success. |
| board.rs State::studio, fresh_board | ses_studio | Resident owns the board, bounds and generation. Charge construction even on failure. Retain the original design across edits. |
| State::replay_board | ses_studio_replay | Replay only Studio calls in order. Release a refused replay candidate. |

Rust tests and their fixtures remain in the reference tree. Generated ABI
files and temporary workspaces are build output. Oracle and adapter code
do not contribute ported lines.
