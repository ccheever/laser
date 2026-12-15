# Contract syntax steps

The parser borrows the cursor group's published tokens and UTF-8 text. K
owns token progress, validation, staging, spans, block frames, diagnostics
and allocation within caller loans. The document owns committed rows,
cells, ranges, ordered edges, text, expression and name logs and CST events.
Only the enclosing cursor can publish a file. Short loans discard the
attempt. Retry with larger disjoint storage. A syntax error retains its
location and progress. Drop unpublished prefixes on cancellation or trap.

| Rust module | Public or parent-visible item | K counterpart | State |
| --- | --- | --- | --- |
| steps | is_launch | cs_is_launch | Borrow a Step tag |
| steps | same_launch | cs_same_launch | Borrow tags and selector bytes |
| steps | launch_word | cs_launch_word | Static spelling table |
| steps | LAUNCH | CS_D_LAUNCH_WORDS | Cursor dispatch table |
| steps | font_decl | cs_p_font_decl | Family name, weight ranges and ordered faces |
| steps | test_decl | cs_p_test_decl | Hosts, launch and perf validation, step order |
| steps | step | cs_p_step | Step and payload rows, expression occurrences |
| steps | str_lit | cs_p_str_lit | String and failure location |
| steps | launch_str | cs_p_launch_str | Nonempty argument |
| steps | step_number | cs_p_step_number | Sign and binary64 value |
| steps | request_method | cs_p_request_method | HTTP method |
| json | json_string | cs_json_string | Escaped byte output |
| json | json_value | cs_p_json_value | Bracket stack and number spelling |
| json | answer_fetch | cs_p_answer_fetch | Response and ordered headers |
| layout_step | expect_layout | cs_p_expect_layout | Measurements, offset, tolerance |
| layout_step | await_step | cs_p_await_step | Keyboard overlap |
| media_session | tap_media_session | cs_p_tap_media_session | Action and seconds |
| media_session | expect_media_session | cs_p_expect_media_session | Action presence or field |
| midi | tap_midi | cs_p_tap_midi | Input bytes or clock |
| midi | expect_midi | cs_p_expect_midi | Output bytes and time |
| midi | prefer_midi | cs_p_prefer_midi | State and port lists |
| sounds | sound_decl | cs_p_sound_decl | Source path |
| sounds | expect_sound | cs_p_expect_sound | Voice clauses |

Run `./check.sh` with the environment in PORTING.md and RUST_TREE
set to the pinned checkout. The coverage table tracks implementation
separately from this interface.
