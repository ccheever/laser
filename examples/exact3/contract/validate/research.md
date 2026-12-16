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
roster.lsrk supplies the missing Stdlib name, arity and unsupported
opcode display tables. The plan schema query operates on a borrowed
schema token tape. This validator needs the fixed Format 7 mappings
from names to IDs and from IDs to arities without a schema input.
No plan source is read during the K build.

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
subtree crosses both unshared weight caps. The expanded corpus includes
all 63 standard-library names, unsupported opcodes, duplicate
declarations, shared forward references, string hash collisions and
differing effect lists. The
private tests probe failed allocations, ordered comparisons, instruction
guards, exact-fit loans and the image used for arena resumption.

## Audit on Laser 2f0700f0

Both targets retained 999 sites approved by Lean and 981 residual
dynamic checks from 378c10b8. The 174 Rust vectors passed on Wasm and
all three native test arms, with 16 more K tests in the native run. The separate table check
reconstructed every Unicode escape boundary from Rust 1.100.1. The
joined library has unique declarations. It uses no eq_at, f32 literal
arithmetic, Slice[i64] or arena_new. Large work arrays belong to the
host. The native test harness allocates its own fixed arrays.

kmutate sampled 328 faults across all nine implementation files. The
initial sample refused 254 without a timeout. We replayed the remaining
74 using the retained mutated binaries for the full-size Rust vectors
and rebuilding with the new private tests where needed. The expanded
vectors detected 38 and the tests detected 32. Four changes are
equivalent, including one in a test. The TSVs retain each result.
The full-size vector number is one-based. An early allocation
failure test missed a write to reserved storage because a subsequent
child operation overwrote the same word. A zero-child case with a
nonzero sentinel now isolates that guard. The original samples span
the compiler rollout. The explicit release gate in [evidence.json](evidence.json)
was rerun in full on 2f0700f0.

The projection assumes valid Rust table relationships, u32-sized offsets
and lengths and typed AST children. There is no exhaustive generator for
arbitrary AST and bytecode pairs. Malformed graphs fabricated outside the
typed boundary, resource exhaustion of the host and Rust panics from
out-of-contract table indices are outside this evidence.

## Integration on Rust 1.100.1

The release gate rejected all 36 explicit source mutations and checked
1,740 smaller native workspaces. The original crate test and all 174
public transcripts passed through the adapter. The unchanged dependent
exact-session-verify reported 114 passed, 6 failed and 16 ignored. The
stock run had identical counts and all six panic excerpts matched after
removing process IDs and the optional Rust backtrace hint. The raw
excerpts retain both. This is the only direct dependent at the pin.
The gate exits nonzero and the three coverage rows remain at rung 2.

## Release baseline

The workload is 10,000 calls to validate_plan on the injected-store
case. The timing includes projection, validation, conversion and answer
checks. Setup is outside the clock. The seven alternating pairs in
[bench.csv](oracle/bench.csv) gave median times of 65.930 ms for Rust
and 170.849 ms for K. Median process peak RSS including setup was
3,840 KiB for Rust and 3,072 KiB for K.

K took longer in six pairs. The median paired difference was +112.907 ms
with an observed range from −21.114 to +161.964 ms. Repeating the same
Rust executable twice per pair gave a median absolute gap of 39.991 ms
in [noise.csv](oracle/noise.csv). These are shared-host samples. They
suggest a slowdown but do not separate the projection, copy, allocation
and K execution costs or establish a portable memory advantage.

## Second audit response on Laser 9d7587d8, 91ed8193 and 335a4d45

[observed] The audit of f871cbfb9 found DagArena answers that differed
from Rust for IDs no node had yet (10 reproductions), 64-bit IDs
truncated to 32 bits, string and record IDs read without a pool check
(73,104 of 1,000,000 generated plans where Rust panicked and K answered),
two unrefused mutations, stale vendored base and a check that passed with
K skipped. AUDIT-RESPONSE.md maps each finding to its change and check.

The arena now carries IDs as word pairs and resolves a child only where
Rust reads it, so a forward reference stays a reference until Rust would
index its tables, and then K raises Rust's panic text. Plan names, types,
write sets and code ranges are resolved in K in the order PlanIdx reads
them. The generated differential compiles components with the real
compiler and corrupts their plans; its last run compared 1,000,448 plans,
399,266 of them Rust panics, with no difference. The vendored syntax
text and type display were one revision behind their owner, which had
moved to base radix; the check now compares every vendored file with its
owner and every base file with the newest snapshot.

Costs [inferred, not measured on this pin]: two words per ID in every
operand and result row, and a lookup per child where the earlier port
dereferenced eagerly. The release baseline below predates these changes
and was not rerun.

Compiler 91ed8193 replaced 9d7587d8 at 18:17 CET on 2026-12-15, during
a full check. Verify runs that overlapped the rollout rejected the
vendored base_scale10 and every caller (fail-closed); the same join
verified unchanged a few minutes later, twice, with no cutpoint failure.
The whole check was then rerun on 91ed8193.
Lean certified 1,135 of 2,252 sites on each target; the rest stay dynamic
checks.

Compiler 335a4d45 (update 6) replaced 91ed8193 at 20:45 CET, during the
first kmutate pass, so that pass was repeated: origin/port/exact3 was
merged, both checks and both kmutate samples ran again on 335a4d45, and
evidence.json and oracle/kmutate hold those runs. The mutation results
were the same fault for fault. Lean certifies 1,135 of 2,242 sites;
the ten fewer are the removed vl_less.

Mutation pass on 91ed8193 and 335a4d45 [observed]. The kmutate driver
now requires each answer at the vector's smallest workspace
(oracle/workspace.txt, regenerated by the gate) and runs 20,000
generated plans against each mutant that passes the vectors. Seed 1, at
most 40 faults per file: 328 faults, 320 refused, 8 survivors, each
argued equivalent in mutation-survivors.tsv. Five vectors were appended
(two actions in both sharing modes, a derive whose plan constant differs
from its AST, a bytecode with a stack height mismatch at a join and one
with a bad join; the first 384 lines are unchanged), and private tests
for string loading rejections, a panic after a refusal, set order,
declared-write refusal and an empty reference list. vl_less had no
caller and was removed.

## Third audit response on Laser 3214567e

[observed] The audit of 549c1a092f rated validate VERIFIED WITH GAPS. It
found no wrong result. It timed DagArena through the adapter as
quadratic (G2): 1,000, 4,000 and 16,000 `mk` calls took 0.005, 0.062
and 1.093 s, where Rust took at most 0.002 s. Each call copied the whole
image into a new request, and K found a node by walking a list.

The arena now stays in the adapter's loan between calls. `vl_resume`
reserves the top 80 words of the loan for the header, copies only the
request's own words (the operands and strings, never the arena) behind
the arena, runs the call and keeps what it made. On a refusal it unlinks
the nodes the call pushed, newest first, and restores the header, so a
retry with a larger loan sees the arena as before; a hash table that
grew during the refused call is kept, since it holds the same nodes. A
node is found through an ID index (header words 6 and 20) that doubles
when full, and the intern table (words 8 and 21) doubles plus one when
it holds twice as many nodes as buckets. Each node keeps its full hash
in word 6, so a rehash reads no children. Private tests test_vl_resume,
test_vl_rehash and test_vl_resume_rehash cover refusal at every point,
the restored header, the kept table and the retry.

Timing (oracle/dag_growth.rs, release, two runs each, raw rows in
oracle/dag_growth.txt) [observed, load average about 190 on a shared
host, so only the shape is claimed]: `mk(Number(i))` for 16,000 nodes
now takes 0.012 to 0.027 s through the adapter; 256,000 nodes take
0.32 to 0.37 s with sharing and 0.18 to 0.21 s without, against Rust's
0.12 to 0.13 s and 0.008 s. Time per node stays flat from 1,000 to
256,000 nodes, so the growth is linear; the constant is 3 to 25 times
Rust's. The remaining cost is the adapter's request (one tape per call)
and K's fuel and bounds checks per word [inferred].

G1 (certify's vendored analyze) does not touch validate. A5, the
audit's surviving mutation (`n>vl_len(...)` made `n>vl_len(...)+1` in
vl_pop_n), was already refused by the private test test_vl_vm_guards.
Vectors 389 to 396 now also put a List on each side of the bound: the
stack exactly full and one item short, for n=2 and n=1000 in both
sharing modes. One short answers `underflow` with or without the guard,
but without it K allocates n+1 words first, so the pinned smallest
workspace refuses A5. Run through oracle/mutate.py, A5 fails
test_vl_vm_guards. With that test set aside, it fails vector 391 (n=2,
one short) at its 601-word minimum.
