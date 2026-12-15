# Native projection study

## Spec encoding

The workload is 50,000 encodes of the same title, symbol and label with
embedded UTF-8 and delimiters. Compare optimized Rust format! with the
release K ABI. Alternate order over seven pairs after a warmup, check
the result bytes, print nanoseconds and buffer capacities. K reuses a
caller buffer. Rust returns a fresh String. Capacities are payload storage
only and exclude stack, allocation overhead and generated code. This is
a descriptive baseline on a shared host, with no parity claim.

Base snapshot 004 supplies byte validation and decimal prefix writing.
A single K encoder serves both private Rust formatters. A short output
leaves only unpublished scratch. A new call restarts at offset zero.

[Observed](baseline.txt) capacities were 64 Rust bytes and 36 K bytes.
The seven paired elapsed times varied enough that a full scene comparison
with allocation accounted for remains necessary. The [32 vectors](oracle/spec.txt)
include empty, multibyte and embedded NUL cases. The standalone Rust probe
extracts the two private functions verbatim and checks agreement.

## Dialog and tab publication

The first joined native and Wasm builds approved 973 sites each and
kept 747 runtime checks. Eight tests including six from unchanged schema
dependencies ran on all arms. The new checks exercise bad offsets and a
short buffer followed by retry. The projection owner loans 128 bytes per
input and result row plus child order, string bytes and explicit stacks.
These simple layouts trade space for visible order. We have no integrated
memory comparison. Source joins strip sibling imports in scratch because
the same loan crosses private functions and Wasm requires one source.
The schema snapshots provide trimming, ASCII role matching, symbol lookup,
header and gradient math. The dialog title selection keeps only the title
from the confirmation rule. Core-plan popover tests, alert parts and scene
command IDs are local because their runtime interfaces were absent.
