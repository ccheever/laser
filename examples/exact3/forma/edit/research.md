# Edit study

## Ownership and cost

The four files use the join from [PLAN.md](../PLAN.md). Source bytes
stay borrowed. Each call creates a K arena of physical lines, a hash
index for targets and a separate store for inserted or rewritten bytes.
The linked list keeps original positions stable. A sibling link tracks
the children of a declaration across insertions. Rust sorts batch
targets bottom-up. K can process them in input order after it has
decided whether additions may precede writes. A new first child can
change the indentation of a later addition, so the mixed path checks
that dependency. An overwritten dial is parsed before the next write.

Byte indices, line IDs and list lengths are u32. The result loan uses
u64 words for progress and byte totals. The group uses the lead's
vendored base 006 UTF-8, whitespace and decimal helpers. Local helpers
replace Rust's hash maps, sets, ASCII comparison, condition membership
and line splices. No other crate, JSON decoder or platform math is
needed inside the four edit modules. The shared declarations appear
once. Sibling record imports cannot remove the join for the private
grammar helpers and the single ABI.

K verifies field limits, controls the run length, chooses diagnostics
and generates each Restore. Undo preserves the difference between an
empty document and one empty line, even when both render identically.
The operation loan is immutable. The caller can discard a speculative
result, grow scratch and retry without changing the input. Rust retains
ownership of the borrowed API representations, backing storage and
calls to other groups. A rename requests both folding projections.
The checker supplies its typed values. K compares the shape, ordered
payloads and icons, with equal signed zeros and unequal NaNs.

Each segment reparses the current text and validates the packet.
Large homogeneous batches share a parse. Long runs of ineligible
operations can repeatedly scan the same bytes. The harness also
allocates fresh scratch for every segment. These costs warrant a
separate integrated profile before a shipping decision.

## Evidence and misses

The [harvest](oracle/harvest.rs) calls the pinned API on copies of all
20 edit, 8 parameter and 19 sweep cases. It adds field boundaries,
CRLF, missing and duplicate targets, conflicting spellings, failed
restores, written kinds and 32 operation sequences from seed 1773.
The three-arm replay compares the 299 [binary packets](oracle/edit.txt)
stored as hex. The [native transcript](oracle/native.txt) records 47
case markers and 87 length and FNV-1a digest pairs for larger or
cross-provider results, including whole plans and multi-step inverses.
A digest is weaker than comparing every byte. The original Rust suites
also assert the public results with their unchanged tests. Private
role and metadata reference helpers are copied only for harvesting.
The integrated editor has no stock implementations of those helpers.

The first named mutation that changed the delimiter before an explicit
kind survived. Adding a written kind and a six-space first child exposed
it. The independent sample exposed a second issue in the tests. A
single hash bucket exercises collisions but hides errors in bucket
choice. The replay now repeats every declaration lookup at widths one
and seven. Extra private probes cover malformed offsets, one-use
condition matches, blank block gaps, retry, short loans and reversed
publication. An identical schema name on system and non-system rows
must share one key even though the selected row can differ.

A large validator with several loops failed the Lean cutpoint check.
Splitting the loops by variant allowed certification. Explicit edit
annotations are required on each mutable slice. Selecting an immutable
prefix after computing its length worked for a retry test that could
not rebind a slice. The macOS linker rejected the SDK 27 TAPI files.
The launcher selects the installed SDK 26 when no SDK is specified.
Generated bindings compile in a separate rlib for the benchmark so the
stock crate retains its unsafe-code restriction.

## Role lookup baseline

[Five interleaved samples](baseline.json) use the optimized stock
role_key and the generated K ABI. Each timed pass performs 600,000
lookups, converts successful IDs to owned spellings and hashes the
answers. Both tables are built before timing. Each process checks
all twelve queries against the opposite implementation. The repeated
Rust control and both measured arms returned the same checksum.

| Arm | Median ms | Range ms | Peak RSS range in bytes |
| --- | ---: | ---: | ---: |
| Rust | 23.32 | 16.06–35.99 | 2,048,000 |
| K | 16.72 | 12.23–25.68 | 1,998,848–2,015,232 |
| Rust control | 22.55 | 18.25–37.85 | 2,048,000–2,064,384 |

K was faster in four pairs and slower in one. The wide spread of the
control on the shared host limits inference. These are whole-process
RSS measurements. The benchmark excludes building the packets and
editing or checking a document. It establishes no end-to-end speedup.

## Final combined gate

[The joined run](evidence.json) assembled core, values, color, check
and edit. Both native64 and wasm32 verified 704 functions, with 4,618
approved sites and 4,291 residual runtime checks on each target.
All 21 tests passed on optimized native, ASan plus UBSan, Pilot and
Node Wasm. Pilot exhausted no fuel. The focused mutation replay
rejected all 29 [named faults](oracle/mutations.tsv) on each of the
three compiler arms. A separate [kmutate run](oracle/mutation-audit.tsv)
selected eight faults per production module with seed 1. It rejected
79 of 80. The [remaining change](mutation-survivors.tsv) visits an
empty final word, writes zero bytes and exits. No trial timed out.

The locked Rust runs matched with 28 source files bypassed, including
the four assigned here. Stock and integrated each passed 279 Forma
tests, 205 contract-lower tests and three normally ignored operand
tests run explicitly. Both runs reproduced the same captured transcript.
The group reached rung 3 on 2,200 source and 2,110 test lines. The
public folding pipeline remains with the sibling group. The crate-wide
flag in the group evidence stays false until the lead settles the
other groups.
