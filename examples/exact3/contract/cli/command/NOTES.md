# Integration notes

## For the lead

No shared record change requested. Use the byte offset of each argument
in a pinned NUL-terminated sequence, with 0xffffffff absent. Discard
unpublished output on every nonzero status of cli_build_options. Eight
u32 cells contain input, output, flags, stdin-as, entry, terminal,
dep-root and target. Bits from low to high encode JSON, errors only,
map, stdin, dev and skip typecheck.

## Waiting on producers

Driver must supply compile_path_for_build, surface and clock advice,
source map costs and check results. Snapshot must supply widget selection
and admission. Edits owns revision-stable fixes, overlays and formatting.
Symbols and gallery own partial reports, preview validation and gallery
cells. Forma server owns request execution and native owns package binding.
The current driver starts compile requests and consumes supplied replies.
It still needs the loaded graph and ordered diagnostic and plan results.
Snapshot needs entry and plan IDs from the manifest and compiler. Edits
can hash both fixture texts and count borrowed diagnostics but cannot
yet produce check_path_source. The symbols element reader cannot
serialize an editor report. Native packaging does not supply the
TypeScript driver. Gallery and forma_server still lack the required jobs.
Use repro/run.py for the driver and edits calls that are available.

### Verify

Stage options and verify with shared.lsrk and base text. Each call
replays immutable history from the same session and generation. A
completion uses five i64 cells for session, generation, zero-based
sequence, result and errno. Unused filesystem fields are zero. Meta
words 0–7 follow CliRequest, word 8 is zero and 9 holds the exit code.
Ops 21, 22 and 23 canonicalize the file, probe the SDK marker, and run
the NUL-separated cwd, executable and argv. A failure is -1 with the
OS error display, child termination by signal is -2. On op 0, handle
0 is silent, 1 is stdout and 2 stderr. Child stdio is inherited.
A short loan leaves the previous ticket intact. Cancellation drops
one synchronous call's loans, with no open handle across requests.

### Dispatch and build

Stage options before dispatch and build_flow. Stage usage separately.
cli_main returns -1 for a short job loan and -2 for malformed argv.
Return 0 publishes a job, 1 requests help, 2 ordinary usage, 3 build
JSON usage, 4 the check conflict. The latter actions use cli_command_usage.
Job word 8 selects one of the 17 handlers in main.rs order, word 9
marks the start of the argument tail after the verb. Within it, words
0, 1, 2, 3, 4 hold input, output, flags, overlay, and name or filter.
An absent input with check stdin selects the default app.contract.
Build jobs use the full eight-word options layout. Pass-through jobs
migrate, verify, vocab and forma retain their full argument tails.

cli_build_step accepts the verb-free argv and five i64 words per
completion for session, generation, sequence, result and expected
operation. See build_flow.lsrk for the numbered callbacks and
response values. Word 4 is an argument offset, word 5 contains option
bits plus module (64), local declaration (128), changed (256) and
declaration available (512). Words 8 and 9 retain the first refusing
operation and exit code. Callbacks pin the same producer-owned results
and release them when the terminal report is consumed. The trace
fixture owns no file handles. No producer is assumed to have committed
on an allocation or transport failure.

TS output slots use CliBuiltTs in shared.lsrk. cli_command_ts_build
takes a decoded result count and optional hex bytes. On success it
returns the decoded prefix length. A -2 publishes only the error
prefix given by size[0]. A -1 permits a fresh attempt on larger loans.

Unix driver discovery uses cli_command_ts_path with raw
tools, XDG, HOME and USERPROFILE OS bytes plus presence bits for the
last three. Canonicalize its candidate and check is_file before spawn.
Return -1 requests capacity and -2 means no candidate. Do not fall
back to another root if an explicit candidate fails its file probe.
The vocabulary join passes argv.tail(job[9]) to cli_vocab_run.

## Update 7 live adapter

For a terminal cli_main action, words 0 and 1 carry stream (1 stdout
or 2 stderr) and exit status. Discard the remaining operand words.
On action zero, successful handlers borrow the offsets in the published
route directly. Build and preflight no longer consume the verb twice.
The build operation numbers above are now used by the scratch CLI.
Rust records OS and producer receipts. The borrowed Options view holds
the original text and the K word loan. Do not retain either beyond the
command. The producer still owns compile failures, advice and publication
payloads. Rust handles producer refusal at the live call sites.

Stage both plan/shared files from vendor/plan plus base json, pull and
radix from vendor/base. cli_command_ts_request takes raw source bytes,
end offsets and the source indices from the plan's module and fetch
rows. It filters by name, including duplicates, and emits the request.
cli_command_ts_reply accepts an externally tagged Ok array and returns
its length, the concatenated unescaped bytes and up to three end offsets.
A -2 requires the diagnostic decoder. Only the pinned Rust error path
is available for malformed input and Err objects. Successes that K
rejects fail the adapter check. cli_command_ts_publish takes indices
into the host publication loans and publishes the order once.

No additional shared record required for these changes. The private
command route and build operand view never leave their K modules.
