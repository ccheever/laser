## For the lead

No shared type change requested. The command consumes NUL-terminated UTF-8
arguments, one terminator per argument after vocab. Zero bytes means no
names. Pass separate output and error loans and three u32s in the order
exit code, stdout bytes, stderr bytes. Retry -1 with those sizes. Consume
neither stream until success. To interleave the streams, pass
4 + 2 * argc words. Word 3 counts pairs. For each pair emit stdout and
stderr up to the two cumulative ends, then emit any remaining bytes.
Use the three-word form when only independent streams matter. See oracle/prepare.py and oracle/stage.py
for the join. Link the generated module independently to avoid duplicate
lower and syntax symbols in a shared source assembly.

The reference main test target aborts with a stack overflow in stack_depth.
Retain the failing invocation and rerun missing cases separately. Stock
vocabulary tests have six failed assertions even in isolation. No rung 3.

The shared diagnostic and compilation records now cover the four call
shapes used here. See compile.lsrk and oracle/turns.py for the separate
link and unchanged imports. The synchronous caller keeps the source,
file, spans and related payloads alive until K publishes the prefix.

* tests/it/vocab.rs needs real text producers for stages 12–19. These
  are parse, resolve_clock_timelines, params, vars, check_text_data_decls,
  unresolved-use validation, check_text_profile and compile_file_output.
  The Rust file and plan leases and the diagnostic payloads still come
  from those producers. The shared driver chooses requests and handles
  refusals. Bake, runner and the separate help, symbols and OS pipe
  paths also need coverage. Content and concept examples use the
  path producers below.
* tests/it/docs.rs also needs stage 10 read_source_in and stage 11
  path lowering. Expose the joined refusal list, raw syntax refusal
  flag, unsorted warning rows and ranks, and the optional SourceMap
  with the Plan. K decides warning suppression and order. The guides
  also use contract::tests, Forma checks and Runner::boot.
* tests/it/vocab/entries.rs needs the same text producers and their
  error IDs and messages for invalid headings, keywords and commands.
  The native-views.md assertion stops the stock test before the
  notification example. A separate scratch target runs that suffix.

On 3214567e the isolated observer matched 53, 114 and 36 real
compiler calls respectively, plus 55 separate inputs. All 19
controls behaved as expected, including the five probes that discard
a marked K publication and return the Rust value. K also assembled
the three marked routes from the guide. See REPORT.md and evidence.json. No test row was raised.
