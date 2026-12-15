# Contract validation findings

## Ownership and dependencies

The typed host projects the Plan tables and syntax nodes and lends backing
storage. The K graph uses stable offsets, an insertion log, 257 hash buckets
and persistent ordered writes. K executes the AST and VM independently,
accounts for DAG and instruction counts, and selects errors. The host mirrors
nodes to implement the Rust reference lifetime of node(). This mirror and
the input copy are real costs. An isolated public arena call copies the
prior image, while whole-plan validation stays in K across bodies.

The join uses unchanged plan types, reader and the Format 7 layout from
plan/code. The Rust validator has its own decoder and tests membership
of the supported subset before reading operands. Using the full plan
decoder would change the first diagnostic for truncated unsupported
operations. vm.lsrk keeps that order and calls the shared byte reader.
The local roster supplies the missing Stdlib name, arity and unsupported
opcode display tables. No plan source is read during the K build.

The vendored syntax helpers provide text and Debug escaping. Their number
helper is the matching upstream version because of a signed flag rename.
Snapshot 002 provides text validation. The word allocator, list operations,
ordered map, hashing and debug rendering for DAG-specific variants are
local. The new plain-record import does not carry the nested PlanError,
booleans or record-valued functions in this join. Joining and normalizing
indentation in scratch works for both targets. A range ending at h[a]
failed the Lean cutpoint check. Binding the end before the loop worked.

## Checks and limitations

The original injected-store case runs in both modes. Cases include malformed
control flow, every truncation of the three-operand send, unknown opcodes,
AST failures, report filtering and seeded changes to floating point payloads.
Arena transcripts compare ID, count and every appended node after each
operation. A shared forward reference exposed a problem with hashing
by pointer. The hash and equality now use public child IDs. Doubling a
subtree crosses both unshared weight caps. The suite compares 81 Rust
vectors, plus two K tests including a short arena loan. All 36 seeded
mutations were refused. Both targets had 999 sites approved by Lean and
981 residual dynamic checks. A separate native sweep of 1,600 capacities
per vector produced zero traps or wrong answers. The runner samples ten.

The projection assumes valid Rust table relationships, u32-sized offsets
and lengths and typed AST children. There is no exhaustive generator for
arbitrary AST and bytecode pairs. Malformed graphs fabricated outside the
typed boundary, resource exhaustion of the host and Rust panics from
out-of-contract table indices are outside this evidence.

The sole dependent fails six tests on stock Rust. The unmodified crate
test passed through the adapter. The failing integration gate remains
enabled. See evidence.json for the two failure sets.

## Baseline

The workload validates the injected-store fixture 10,000 times and
compares the entire report per call. Seven alternating release pairs
gave median elapsed times of 19.609 ms in Rust and 50.256 ms through
K. Median process peak RSS was 3,072 and 3,840 KiB respectively, including
setup. The samples in oracle/bench.csv predate the forward-reference
and reader refresh. These shared-host observations include adapter
allocation and conversion. They do not predict large plan performance.

The final dependent run and stock control each reported 114 passed,
6 failed and 16 ignored. All six captured panic excerpts matched after
normalizing process IDs. The full public transcript also matched on 81
cases through the Rust adapter, including arena reuse across calls.
The capacity probes were added during the mutation run and executed
separately on the same K build. The current runner includes both.
