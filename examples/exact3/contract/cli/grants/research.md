# Grant scan experiment

The base revision 03cc742837 already contains both implementations and
their adapter. The group ledger uses physical lines throughout. The shared
CLI report describes the original lexer, scan-state and publication trials.

## Measurement protocol

Use every lexer input in the reader transcript in its original order.
Compare optimized Rust with the optimized K reader through its Rust
binding, including construction and destruction of the public result.
Check every result before timing. Warm both paths and alternate order
in repeated pairs, with a second Rust pass as a noise control. Report
elapsed nanoseconds and peak live requested heap bytes above each
pass's starting point. Keep raw samples. The shared host and a single
workload do not establish replacement parity.

## Reader baseline

On Linux x86-64, compiler 3214567e and rustc 1.100.1, the [eleven
pairs](oracle/bench.csv) each run 100 passes over 251 inputs. Median
time was 26.91 ms for Rust, 43.69 ms through K and 26.97 ms for the Rust
control. The median paired K/Rust ratio was 1.65. The host load averages
were 159.73, 164.69 and 168.78. One Rust batch took 51.03 ms. These are
shared-machine observations without an isolation or parity claim.

A separate allocator-instrumented run saw 827 bytes of extra live Rust
heap at peak for the reference and 4,756 for the K adapter. The reader
uses caller-provided arrays for scalar offsets, stacks, work bytes and
output ranges. The measurement includes these loans and owned strings.
It excludes stack, allocator overhead, the resident input and other
process memory. The initial benchmark build lacked the binding import
in its scratch module (E0433). The corrected harness checks every field,
including unknown versus empty, before either measurement.

## Committing file ranges

The original adapter materialized every Lit as a Rust String and appended
its bytes to another Rust vector. The new K collector lexes raw bytes
directly into the unused output suffix and packs literal contents in a
second loan. It advances the two counts only on complete success. The
adapter truncates both loans to the returned prefix, including after
invalid UTF-8, unknown syntax or a short loan. The per-call arrays follow
the synchronous storage examples in directory.lsrk and layout_graph.lsrk.
No directory or lifetime graph implementation was needed.

A first collector run passed 218 of 252 tests. The test driver expected
a short-loan refusal for unknown syntax even though no output size was
known. The short-loan probes now use valid results. Unknown syntax and
invalid bytes must return their original status and preserve the prefix.
All 252 cases passed. The first 40 seeded changes left one survivor. For
a zero-word append, skipping two self-assignments makes no difference.

The unmodified Rust implementation supplies the expected literal rows.
The app check also exercises a separate control where the adapter skips
collection or clears the returned rows. The lexer and app controls check
both an early return and an exact Rust substitution. Only scratch bindings
record successful K returns. No test hooks enter the integration adapter.

## Expanded Wasm check

The first group refresh stopped at build_wasm_literals. The single-case
reproduction and the subsequent use-table failure are recorded in the
lane blocker log. Moving the comparisons into slice helpers lets the caller
retain the exact count and one-word-short checks. This changes test code
for tokens, keywords, literals and uses, so all four samples are rerun.
The existing CLI runner supplies the content hashes for retaining other
unchanged mutation samples. Retained samples retain their original pin.

## Compiler change

The original 13 modules had 527 approved sites and 383 residual sites
on 335a4d45. Under 3214567e the escape reader gained seven approvals.
No module lost approvals. The new collector contributed 12 approvals
and 14 residual sites, bringing the totals to 546 and 390. The counts
come from one verify command per production module. Static library builds
and Wasm test builds include overlapping imports.

## Dependency and storage boundaries

The shared CLI join supplies the base text and number operations, JSON
value reader, grant and seam parsers, plan analysis, lower tables and
diagnostic representation. The K snapshot of contract syntax also
provides the lexer. This group copied its source order, Rust vector
helper and K comparison helper into vendor/syntax. The scratch join
enlarges the replay buffers for the notebook fixture. No new external
library implementation was needed. Rust still converts the syntax tree
and tables into rows, executes requested OS operations, allocates backing
memory and constructs public owned results. The grant algorithms use
call-local loans, with u32 indexing and no persistent cache.
