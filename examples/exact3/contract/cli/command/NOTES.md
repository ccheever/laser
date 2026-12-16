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
None of these groups supplied executable modules at interface freeze.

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
