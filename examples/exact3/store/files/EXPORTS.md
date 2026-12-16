# Numbered file I/O v1

| Needed by | Rust interface | Public K form | File to vendor |
|---|---|---|---|
| store/web | `exact_store_files::Refusal` | `SflRefusal`, `sfl_refusal`, `sfl_code_reply` | [shared/io.lsrk](shared/io.lsrk) |
| store/web | `exact_store_files::FileLayer` and the run-file extensions | `SflRequest`, `SflReply`, `SflIo`, request constructors and completion functions | [shared/io.lsrk](shared/io.lsrk) |

Copy **one file** beside the importing K program. It has no other imports.
Import only the symbols used. The [import tests](shared/io_tests.lsrk)
show the calls. Keep v1 names, types and field order fixed.

| Record | Fields in declaration order |
|---|---|
| `SflRefusal` | `status: u32`, `reason: u32` |
| `SflRequest` | `op: u32`, `file: u32`, `at: u64`, `bytes: u64` |
| `SflReply` | `status: u32`, `length: u64`, `reason: u32` |
| `SflIo` | `op: u32`, `file: u32`, `offset: u64`, `length: u64`, `answer: u64`, `tag: u32`, `count: u32`, `state: u32` |

## Refusals and replies

Use `sfl_refusal(status:, reason:)` for an error and
`sfl_code_reply(status:, length:, reason:)` for a completion.
Length carries the provider's u64 result, including a successful file
length. Pass zero for operations with no numeric result.

| Status | Meaning | Reason |
|---:|---|---|
| 0 | Success, replies only | 0 |
| 1 | NotFound | 0 |
| 2 | ShortRead | 0 |
| 3 | NoSpace | 0 |
| 4 | Host | Provider's u32 reason code |
| 5 | AccessDenied | Provider's u32 reason code |
| 6 | Invalid input to a constructor | 0 |

The provider retains the text behind each reason code while the caller
uses the reply. Status distinguishes Host from AccessDenied even for the
same code. AccessDenied remains representable on Wasm. The joined text
adapter `sfl_reply` validates UTF-8 and uses the accompanying byte loan's
length as its reason field. Keep that loan for text comparison.

## Requests

| Op | Constructor | Request fields |
|---:|---|---|
| 1 | `sfl_len(file)` | Zero position and byte count |
| 2 | `sfl_read(file:, at:, edit dst:)` | Destination length |
| 3 | `sfl_write(file:, at:, src:)` | Source length |
| 4 | `sfl_truncate(file:, len:)` | New length in `at`, zero bytes |
| 5 | `sfl_flush(file)` | Zero position and byte count |
| 6 | `sfl_read_into(file:, at:, bytes:)` | Total bytes across ordered destinations |
| 7 | `sfl_advise(file:, at:, bytes:)` | File, offset and length of an extent |

Operations 6 and 7 expose the web `RunFiles` extensions. The caller retains
the buffers and extent list. For a batch, `tag` and `count` select its
first row and row count. The host reads the remaining descriptors there.
A write refusal may leave bytes behind. Flush separately for durability.

## Replacing SwIo

The web row can migrate by renaming `SwIo` to `SflIo` and `sw_io_` to
`sfl_io_` in the import and calls. The raw functions preserve the
consumer's operation numbers, including its checksum and accounting
requests. Use the numbered-file operation table above only with the
typed constructors.

1. Create a row with `sfl_io_new()`. Issue a typed request with
   `sfl_io_submit(edit r:, req:, tag:, count:)`, or a raw request with
   `sfl_io_ask(edit r:, op:, file:, offset:, length:, tag:, count:)`.
   Op zero and a second ask while pending return false without edits.
2. `sfl_io_holds(r:, op:, tag:)` matches pending and answered requests.
   The provider borrows the buffers until it completes this row.
3. Use `sfl_io_complete(edit r:, reply:)` for a typed reply. Keep the
   reply for its reason code. The row carries the length on success and
   the refusal status on error. A malformed reply leaves the row pending.
   For a raw result, use `sfl_io_answer(edit r:, state:, answer:)`.
4. `sfl_io_take(edit r:)` returns 2 for done, 3 for short or 4 for refused,
   freeing the row and preserving the fields. It returns 0 for a free
   or pending row. State 1 means pending. An answered row may also be
   reused directly by asking again.
