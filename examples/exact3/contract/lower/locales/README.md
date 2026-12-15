# Contract lowering • locales

The table defines this group's interface in the [shared build](../PLAN.md).
See [coverage.csv](coverage.csv) for implemented scope. All functions are
synchronous. The job lends checked syntax and disjoint output storage. K
owns the decisions, scratch, emitted order and choice of diagnostic span.
The caller retains the original span including its expression occurrence.
No loan survives a call. A trap discards the unpublished result.

| Rust | K | State and publication |
|---|---|---|
| formats::FIELDS | CL_FORMATS_FIELDS | Immutable field order |
| formats::record, records | cl_formats_record, cl_formats_records | K owns CLDR data, lookup, parent patches, byte assembly and default suppression. Caller takes completed byte ranges. |
| intersect::css_number, margin | cl_intersect_css_number, cl_intersect_margin | K checks grammar, finiteness and units and writes lowercase bytes. Original expression span on success and attribute span on refusal. |
| live_time::INSTANT_REFUSAL, check | CL_LIVE_TIME_INSTANT_REFUSAL, cl_live_time_check | K selects the first error from ordered attributes and the interval checks. |
| frames::web_page, check | cl_frames_web_page, cl_frames_check | K owns frame policy and source precedence. |
| frames::is_frame_command, check_command | cl_frames_is_frame_command, cl_frames_check_command | K resolves targets against the view, including indeterminate IDs, and checks capture destinations. |
| media::Literal, literal, check | ClLiteral, cl_media_literal, cl_media_check | Frozen tags 0–5, Words payload selects preload or crossorigin. K owns choices, tokenization and ranges. |
| media::AUDIO, audio_rows | CL_MEDIA_AUDIO, cl_media_audio_rows | Immutable tag. K stages an ordered projection of copied and implied rows for the element visitor. |
| media::SESSION_ACTIONS, check_session | CL_MEDIA_SESSION_ACTIONS, cl_media_check_session | K owns metadata precedence, actions and offset checks. |
| Lowerer::media_metadata | cl_media_metadata | K selects field expressions and prop targets. Expression compiler and plan builder consume requests in order. |
| Lowerer::text_call | cl_strings_text_call | K sequences locale setup, key use, placeholder compilation, conversion, list, call and site publication. |
| Lowerer::push_format_locale | cl_strings_push_format_locale | Job owns three-state format slot. K chooses initialization or reuse and what to load. |
| Lowerer::bake_texts | cl_declare_strings | K chooses tables, slot, direction, retained keys, formats and publication. Job owns Plan and tables. |

Run ./check.sh with the environment in PORTING.md. Run ./check.sh bench
for alternating pairs of optimized Rust and K on CSS number recognition.
Each sample uses the same fixed input batch and checks its accepted count.
Report raw elapsed nanoseconds and peak process RSS. No parity claim.
