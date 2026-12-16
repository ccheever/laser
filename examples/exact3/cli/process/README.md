# CLI process and terminal

The first section replaces cli/src/render.rs. Run ./process/check.sh
from the CLI directory with the environment in [the crate guide](../README.md).
Use k for the three K arms and Wasm, sample for just Wasm, or bench
for paired timings. The integration runner installs the adapter over
the original render module.

| Rust entry | K entry | Boundary |
|---|---|---|
| render::envelope | xcli_render | Borrow the envelope fields until the terminal string is published. |
| Diagnostic and Value serialization | xcli_render_field | Walk a caller-owned stack and the shared fix diagnostic field schema. |
| render_argv and render | dg_arg and dg_render | The unchanged diagnostic provider quotes arguments and walks consequences. |

The first four words of the envelope loan carry verdict, signed exit
code and both halves of elapsed milliseconds. The next eight words
locate text, findings, next commands, artifacts, tool, version, argv
and input. Within each region a string starts with its byte length.
Sequences start with a count. An optional starts with zero or one.
Enum tags follow the Rust declaration order. A Value carries its
variant and raw scalar bits or the child count. No rendered strings
or JSON fragments cross from the host.

K controls layout, escaping, width, punctuation and number conversion.
It measures the rendered commands in Unicode scalars, rewinds the
private writer and publishes them with padding. A negative result
discards all output. Retry −1 with larger scratch. Treat −2 as a
malformed transfer. Rust lends storage and reconstructs the String.

## Process records

public_location calls xcli_public_location. internal, panic_record
and output_failed call xcli_process_record. The host extracts the
panic payload type and optional source fields. K determines the
public path, title, text, expected and actual values and command.
The result length includes every field even when the loan is short.
Discard short output. A zero record length signals an unknown operation.

## Printing

emit uses xcli_process_json for the versioned envelope and xcli_emit
for stream selection, progress, flush, retry and final status. The
additional JSON loan carries envelope version, optional verb and the
result Value. K formats the declared fields in order. It quotes strings,
preserves number types and emits exactly one final newline.

The six-word stream loan retains the operation, next byte, extent,
exit bits, reporting mode and selected destination. Results 1 and 2
request JSON and terminal output. Results 3 and 4 request writes,
5 and 6 flushes, and 7 and 8 report failed output on stderr.
Result 9 publishes the exit code. Zero rejects a completion.
xcli_emit_detail provides the zero-progress write message.

| Rust entry | K entry | Boundary |
|---|---|---|
| operation | xcli_operation | One-based row in the frozen grammar or zero. |
| decode, run_os, main flags | xcli_os_args | Borrow counted Unix byte strings. Return flags, guessed row, lossy argv and all encoding diagnostics. |
