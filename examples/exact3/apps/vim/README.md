# vim in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| buffer::Register (text, linewise), SearchHit (row, start, end), Buffer (lines, path, dirty, register, search_query, search_hits) | vim_edit owns UTF-8 lines, revisions, history, register and search. Host mirrors public fields |
| Buffer::default, from_text, open_file, save, text, line, line_char_len, clamp_pos | vim_load, vim_save, vim_line, vim_chars, vim_clamp. Save completion commits destination and revision |
| Buffer::insert_text, insert_newline, backspace, delete_char, replace_char, open_line_below, open_line_above, yank_range, delete_range, paste, undo, redo | vim_edit splices and exchanges inverse deltas |
| Buffer::set_search, refresh_search, next_search_hit | vim_search, vim_next own ordered non-overlapping hits and wrap |
| APP_IBC_BYTES, APP_TS_SOURCE, precompiled_app_module | build artifacts and original TypeScript remain host inputs |
| ModalState (mode, row, col, count, pending, anchor_row, anchor_col, cmd, last_search, help), Default | vim_step owns modal projection and cursor |
| VimHost (buffer, modal, message, top_row, view_cols, view_rows, quit_requested, last_seq, js_faults), new, with_module, open_file, replace_module, template_resets | vim_step owns editor session. Host supplies Ibex instance, module replacement and reset counts |
| VimHost::process_key, build_frame, CallHandler::call, cursor_override, should_quit, on_resize | vim_step and vim_frame apply intents, ex commands, viewport and cursor |
| terminal_contract_path, terminal_links | host path and generated module. Cargo build and interactive main are host boundaries |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples.
The Rust oracle and benchmark contain 152 lines. The adapter contains 779 lines, including Ibex shape declarations and host dispatch. See research.md for remaining Rust ownership.
