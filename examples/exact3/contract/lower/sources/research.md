# Source lowering experiment

## Pointer slice

Workload and rule are fixed in the README. Each batch checks 250,000
pointers through Rust str or K byte slices. The K ABI validates UTF-8
again. Neither pointer loop allocates. The process peak includes both
implementations and the harness. Shared-machine noise and different
boundary work preclude a performance conclusion. Keep shipping Rust.

The slice uses explicit indices as in directory and layout_graph.
Lean leaves the lookahead bound checked dynamically. Mutation of the
escape alphabet exercises the otherwise valid path.

[Raw pairs](oracle/bench.txt) show K slower on this small workload,
with 1,536 KiB joint process peak RSS. The original build failed with
`error[E0463]: can't find crate for contract_lower` using only release/deps.
The harness now includes release/build/*/*/out from pinned Cargo.
The first evidence writer read a nonexistent laser-pin. It now reads
compiler-pin and hashes the executable.

## Root names

base 004 table uses byte comparison on collisions. The caller lends a
zeroable table and dense index list. The Rust adapter projects that list
back to the required HashMap type. 22 oracle cases include every split
of duplicate, empty and Unicode names. The group vendors Ct shared and URL
from contract/types and base 004 table unchanged. Foundation provides the
other base imports. Use one copy of each on assembly.

## Request text

The first 137 vectors include every inline fetch test input. The private
Rust helpers are compiled verbatim. Public calls link contract-lower.
The K template scan validates the entire line before emitting its first
secret. Statement projection retains lexical order and span identity.
A preliminary kmutate invocation could not run the bash source builtin
under sh (exit 127). The runner now invokes bash explicitly.

## Pages, signatures and schedules

The Rust driver links exact-plan and contract-types, uses the pinned
pages and timers modules unchanged and supplies literal expression
completions. A load_item instruction supplies a failing query key.
The K request dispatcher stops on the original scope or query-key
failure and retains the full cap. The timer vectors compare name lookup,
all schedule fields, gate selection, defaults, offending option and exact
error bytes, including infinity and NaN. The base 005 number renderer
supplies milliseconds. Sequence vectors compare all eight code requests
and the ended action. The signature stack visits ordered record fields
and handles a shape referring to itself. Borrowed payloads require a
live Ct generation until the builder copies them.

The first adapter build failed with `error: missing documentation for a
function` for header_secrets and send_using. After documenting those
functions the default contract-lower suite passed 205 tests. These tests
exercise source loading and the name map. They provide no timing claim
or guarantee that every surface and timer branch was reached.

## Tool reach

Forty additional cases link the pinned tools module with a real PlanBuilder.
They exercise skipped, pure, impure and unknown commands, recursion, direct
before indirect order, mutation continuations, conditions, child tools and
duplicate names. K uses three words per action for seen state and the
suspended caller. The syntax projection flattens nested bodies in source
order. First run of the fixture failed with E0451 on private surfaces.
Constructing ComponentTypes through Default then setting derives works.

## Request construction

Request rows borrow UTF-8 ranges and keep the first secret. Template
failure precedes a header newline. The ordered error stream can carry
both a fragment failure and an invalid origin. Local Plan projections
implement field pointers and form query decoding including malformed
UTF-8 replacement. Neither API was in the available Plan snapshot.
The first replay of the extended corpus failed test_cl_sources_230 on
all arms. The wrong unmatched-brace message was selected for a closing
brace. The Rust vector identified the differing bytes. The first page
fault campaign found a surviving invalid-stage/short-buffer guard, so
the K tests now exercise both conditions. No oracle answer was changed.
