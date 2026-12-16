# Store web group A

This group owns the format 1 and native partition codecs. The [join plan](../PLAN.md)
fixes the types, vendor modules and order. The A check needs the pinned port environment and
`RUST_TREE` pointing at Exact3. When unset, the check uses `EXACT3_BASE`.
The harness uses Python 3.9 or later. It needs no results from other groups.

## Reproduction

Run `./check.sh` for the Cargo oracle, recorded vector comparison, three
`laser test` arms, Lean checks, Wasm replay, two million generated native
comparisons across two seeds, targeted source mutations and the integrated Rust suites.
Before integration, the check compares overflow policies separately
from debug assertions. It exercises each active entry from the installed
adapter with an ordinary K response and a changed response. A separate
binary for each entry calls K and substitutes the Rust answer. The check
requires each such substitution to fail at that entry.
The last step runs ordinary, observe and scheduled cases of
`exact-store-web` and `exact-store-web-host` and disables selected K exports
one at a time. A passing run replaces [evidence.json](evidence.json).
The join starts with the shared vendor modules and types and ends with A.
The compiler can build this K without a Rust tree. The reference, harness
and adapter are needed to run the comparisons.

Use `./check.sh record` only to regenerate `oracle/vectors.gz` from the
reference and private loan checks. The default run compares these with
freshly collected answers. On a CPU feature change both the saved and current
feature-dependent cases run. The two deterministic streams each cover
one million trials. Use `./check.sh generate 0x1234` to run the default
stream and a second nonzero u64 seed of your choice. See the
[audit response](AUDIT-RESPONSE.md) for the controls.
`./oracle/sweep.sh` reruns the separate kmutate survey on all nine K files.
Pass the stems whose source or vectors changed, for example
`./oracle/sweep.sh layout`. The two-job survey runs the file's tests
first. Only survivors need the full Wasm replay. The script checks
the result against [mutation-survivors.tsv](mutation-survivors.tsv).
The raw reports land beside the build output under `web_a/`.
The default check validates [survey metadata](oracle/sweep-pins.json)
against the per-file compiler pin, source, effective K calls, selected
vectors, test drivers, types, vendor files and report. Use `./check.sh focus`
for replay, Lean, Wasm and 2,000 trials per seed during iteration. Only
the full run writes evidence.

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
| word, u32_at, u64_at | sw_a_word_fits, sw_word, sw_a_u32_at, sw_a_u64_at | Codec checks the full offset and reads little endian |
| crc_table, TABLE, crc_byte | SW_CAST, sw_crc_update | Immutable ROM and a per-call accumulator |
| Wide, Tables, Instructions, new, for_reads, corrupt, update | sw_a_form, sw_a_table_bytes, sw_wide_new, sw_corrupt, sw_a_wide, sw_crc_prefix, sw_a_register | Replay or job lends the 4096-word backing until drop. K selects the form, initializes the tables and splits off the tail |
| Checksum, Default, update, extend, finish | sw_a_initial, sw_a_scalar, sw_a_extend, sw_finish | Caller carries the accumulator between synchronous loans |
| checksum, checksum_by | sw_a_stream, sw_a_window, sw_a_form, sw_a_scalar, sw_a_wide | K owns the part index, accumulator and finish |
| header, kind, boundary | sw_{header,kind,boundary} | Codec writes one header and returns kind, error or aligned offset |
| decode_entry, entry_header, encode_entry | sw_a_decode_extent, sw_a_reserve, sw_{entry_header,encode_entry} | Codec returns lengths and consumed bytes, reader lends the original key and value |
| write_span, READ_BYTES, work, scalar_span | sw_read_work, sw_a_carry, sw_a_form, group H observer | Host lends thread-local counters and clocks. K determines byte charges |
| native::Instructions, available, for_reads, crc32_instructions | sw_a_form, sw_ieee_instructions | Host detects features, K selects polynomial and form |
| native::update, update_crc32, Instructions::{update,update_crc32} | sw_a_register, sw_a_instruction | K selects each byte or little-endian word. Host executes one processor instruction per request |
| native::update_selected, extend, checksum, checksum_by | sw_a_form, sw_a_copy, sw_a_stream, sw_checksum | K chooses step, copy and span class |

| Rust in native | K counterpart | Owner |
|---|---|---|
| UNIT, COPY_LIMIT, VERSION, SELECTED, SLOTS, HEADS, SLOT_FILES, LISTED_FILES, RUN_HEADER | SW_ followed by the same name | Shared constants |
| change_header, header_version, header, version_kind, version_of | sw_{change_header,header_version,native_header,version_kind}, version selection in sw_native_header | Codec validates before editing |
| CRC32, CRC32_EIGHT, crc32, crc32_eight, take_crc32_bytes | SW_IEEE and SW_IEEE1..7, sw_crc32, sw_crc_eight, sw_a_stream, sw_take_crc32_bytes | K owns ROM, part order, accumulator and meter edits. Host lends one cell per thread |
| Selector { partition, store }, selector_bytes, read_selector | SwSelector with two SwId pairs, sw_{selector_bytes,read_selector} | Codec |
| Slot { store, generation, epoch, next, flags, logs, files, ids, frames, firsts, epochs, end, commit, root, ends, durable, synced }, log_name | SwSlot, sw_log_name | Codec packs 25 u64 words in field order, with two interleaved SwLogRef records and frozen/live ends |
| slot_bytes, layout_slot_bytes, fits, read_layout, head_layout | sw_{slot_bytes,layout_slot_bytes,fits,read_layout}, head flag | Layout owner lends a 27-word header, five words per file, the write-only root presence word and a separate loan of sorted overflow numbers |
| read_slot, read_root, read_head | sw_read_slot with head flag, sw_read_head | Codec authenticates before projecting |
| Slots { root, layout, roots, heads, view, anchor }, HeadView { durable, class } | SwSlots, SwHeadView, sw_head_view | Directory receives selected root, anchor, durable, newest and oldest class indices, maximum head generation, valid mask and seven slots |
| Heads { Sound, Twins, FirstSlot, Above }, read_slots, read_slots_by | rule 0..3, sw_a_open_slots, sw_{read_slots,read_slots_by} | K selects a root, reads its layout and publishes both with the meter |
| slots_length, slots_version, validate_epoch | sw_{slots_length,slots_version,validate_epoch} | Codec |
| run_header, run_file | sw_{run_header,run_file} | Codec |
| manifest_logs, manifest_with, manifest_shown, manifest_files, validate_options | sw_{manifest_logs,manifest_with,manifest_shown,manifest_files,validate_options} | Codec writes a 184-byte image or returns generation, first, next, two logs, count and ordered run numbers |
| parts, runs, group reexports log_first, log_view, replay, replay_by, segment_data, Chain, Group, Ids, Replay, Segment, FRAME, HOST, NO_SEGMENT | groups E, I, J, K and F as in the [crate interface](../README.md) | Other groups own their definitions |

## Adapter boundaries

Rust allocates the backing for borrowed outputs and for the table size
requested by K. It converts statuses and optional fields, holds CPU feature
tokens, executes intrinsics and hosts observer cells and clock spans.
The caller discards an unpublished result on failure. The temporary K
cursors are local to one synchronous call. The adapter targets native
Unix x86-64 and AArch64. Local results cover x86-64. The original audit also ran on arm64. The Wasm replay
uses the K exports directly. A portable embedded header uses the K table
and has no separate processor time span. The host cannot recover all
nested READ_BYTES observations from those calls. See [research.md](research.md).

Scaffolding by physical line count, excluded from the port totals

| Group A files | Lines |
|---|---:|
| Rust collectors, generators and overflow probes | 707 |
| Private K loan and cursor tests | 302 |
| Nine Python harness files in oracle | 608 |
| Shell runners and JavaScript refusal check | 43 |
| Rust adapter fragments and Python installers | 437 |
| Rust and Python entry controls in oracle/r9 | 246 |
| Entry recipe files in oracle/r9 | 57 |

The harness also reads the shared [crate oracle](../oracle). The nine
shared Rust collector and benchmark files total 2,052 lines, including
sections used only by other groups. Its shared Wasm runner is 11 lines.
The shared overlay installer, bypass controls, codec and slot projections
total 717 lines. Generated bindings and result data are excluded.
