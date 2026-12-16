# Store web group A

This group owns the format 1 and native partition codecs. The [join plan](../PLAN.md)
fixes the types, vendor modules and order. The existing group implements the
wire formats. The interface below includes the remaining work on dispatch and
observation. Run `./check.sh` with the port environment and `RUST_TREE` set.
`./check.sh bench` measures nine alternating pairs of eight CRC-32s over
the same 1 MiB SplitMix64 buffer from the Rust test, with a Rust repeat
and process peak RSS. Compare medians after one warm-up per implementation.

## Interface and ownership

Names in braces expand in order. All entry points below borrow their input
and output only until return. The caller owns the enclosing Vec or file,
and publishes the prefix or descriptor only after success. No codec retains
a pointer. A failed parse leaves the reader position unchanged. A trap
discards temporary work. The native observer counts the enclosing checksum
even if a later comparison rejects the result.

| Rust in format | K counterpart | Owner |
|---|---|---|
| ENTRY_HEADER, UNIT, MAGIC, WIDE_BYTES | SA_ENTRY_HEADER_BYTES, SW_UNIT, SW_MAGIC, SW_A_WIDE_BYTES | Constant data |
| damage, file_error | SA_RECOVERY, sw_file_error | Codec selects refusal, host carries the reason bytes |
| word, u32_at, u64_at | sw_word, sw_a_u32_at, sw_a_u64_at | Codec checks the full offset and reads little endian |
| crc_table, TABLE, crc_byte | SW_CAST, sw_crc_update | Immutable ROM and a per-call accumulator |
| Wide, Tables, Instructions, new, for_reads, corrupt, update | sw_a_form, sw_wide_new, sw_corrupt, sw_wide_update, sw_crc_prefix, sw_a_instruction | Replay or job lends the 4096-word backing until drop. K selects the form, initializes the tables and splits off the tail |
| Checksum, Default, update, extend, finish | raw u32, SW_NONE, sw_checksum, sw_extend, sw_finish | Caller carries the accumulator between synchronous loans |
| checksum, checksum_by | sw_crc_next, sw_a_form, sw_checksum, sw_wide_update | K owns the part index, accumulator and finish |
| header, kind, boundary | sw_{header,kind,boundary} | Codec writes one header and returns kind, error or aligned offset |
| decode_entry, entry_header, encode_entry | sw_{decode_entry,entry_header,encode_entry} | Codec returns lengths and consumed bytes, reader lends the original key and value |
| write_span, READ_BYTES, work, scalar_span | sw_read_work, sw_a_form, group H observer | Host lends thread-local counters and clocks. K determines byte charges |
| native::Instructions, available, for_reads, crc32_instructions | sw_a_form, sw_ieee_instructions | Host detects features, K selects polynomial and form |
| native::update, update_crc32, Instructions::{update,update_crc32} | sw_a_instruction | K selects each byte or little-endian word. Host executes one processor instruction per request |
| native::update_selected, extend, checksum, checksum_by | sw_a_form, sw_a_copy, sw_crc_next, sw_checksum | K chooses step, copy and span class |

| Rust in native | K counterpart | Owner |
|---|---|---|
| UNIT, COPY_LIMIT, VERSION, SELECTED, SLOTS, HEADS, SLOT_FILES, LISTED_FILES, RUN_HEADER | SW_ followed by the same name | Shared constants |
| change_header, header_version, header, version_kind, version_of | sw_{change_header,header_version,native_header,version_kind}, version selection in sw_native_header | Codec validates before editing |
| CRC32, CRC32_EIGHT, crc32, crc32_eight, take_crc32_bytes | SW_IEEE and SW_IEEE1..7, sw_crc32, sw_crc_eight, sw_a_ieee_next, sw_take_crc32_bytes | K owns ROM, part order, accumulator and meter edits. Host lends one cell per thread |
| Selector { partition, store }, selector_bytes, read_selector | SwSelector with two SwId pairs, sw_{selector_bytes,read_selector} | Codec |
| Slot { store, generation, epoch, next, flags, logs, files, ids, frames, firsts, epochs, end, commit, root, ends, durable, synced }, log_name | SwSlot, sw_log_name | Codec packs 25 u64 words in field order, with two interleaved SwLogRef records and frozen/live ends |
| slot_bytes, layout_slot_bytes, fits, read_layout, head_layout | sw_{slot_bytes,layout_slot_bytes,fits,read_layout}, head flag | Layout owner lends a 27-word header, five words per file and the sorted overflow numbers |
| read_slot, read_root, read_head | sw_read_slot with head flag, sw_read_head | Codec authenticates before projecting |
| Slots { root, layout, roots, heads, view, anchor }, HeadView { durable, class } | SwSlots, SwHeadView, sw_head_view | Directory receives selected root, anchor, durable, newest and oldest class indices, maximum head generation, valid mask and seven slots |
| Heads { Sound, Twins, FirstSlot, Above }, read_slots, read_slots_by | rule 0..3, sw_{read_slots,read_slots_by} | Codec publishes the selection after checking all counters and identities |
| slots_length, slots_version, validate_epoch | sw_{slots_length,slots_version,validate_epoch} | Codec |
| run_header, run_file | sw_{run_header,run_file} | Codec |
| manifest_logs, manifest_with, manifest_shown, manifest_files, validate_options | sw_{manifest_logs,manifest_with,manifest_shown,manifest_files,validate_options} | Codec writes a 184-byte image or returns generation, first, next, two logs, count and ordered run numbers |
| parts, runs, group reexports log_first, log_view, replay, replay_by, segment_data, Chain, Group, Ids, Replay, Segment, FRAME, HOST, NO_SEGMENT | groups E, I, J, K and F as in the [crate interface](../README.md) | Other groups own their definitions |
