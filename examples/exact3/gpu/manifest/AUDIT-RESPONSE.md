# GPU manifest audit response

The audit covered 310118ca. These changes follow the merged porting
instructions at 4c2a6677. The new runs were on Linux x86-64. The exact
tool pins, hashes and counts are in evidence.json.

## 1. Unterminated SPIR-V import

[observed] I added the five-word import with following opcodes 0 and
256, plus corresponding valid six-word imports, to oracle/audit.rs
before touching the parser. The original archive produced six mismatches
on ops 15, 26 and 27. K accepted both modules, encoded both bundles and
decoded both files. Rust refused each with the extended-instruction-set
error. gm_instructions now requires room for the NUL in the same
instruction. All six mismatches disappeared. The a-import-count6
mutation restores the faulty comparison.

## 2. Cross-platform check

- Pilot uses a separate target directory and disables release LTO for
  its Rust dependencies. This keeps thin-LTO LLVM bitcode out of the
  system linker's inputs. The Linux Wasm linker workaround only runs
  on Linux.
- The stock, recorded and integrated manifest names and totals are
  compared. The bake unit and integration totals come from Cargo on
  the machine running the check. The corruption count comes from both
  the original test and the integrated one.
- The evidence collector checks the files in the Rust checkout and
  counts newline bytes. It writes a sibling temporary file and renames
  it only on success. I verified that a failed run with a deliberately
  absent GPU workspace left the prior evidence intact.
- The benchmark reads getrusage in each process and converts Darwin
  bytes to KiB. The updated paired baseline includes conversion to
  and from the typed arena.
- check.sh and its helpers use the caller's tools, trees and build
  directories. I built a fresh archive of the crate with no Exact3
  checkout, no lane variables and an empty cache using `check.sh build`.
  The regular check also compares the committed GM_ESCAPES table with
  the output of oracle/printable.rs.

[observed] I could only run Linux locally. Apple Silicon execution
still needs a macOS host. No remote commands were used for testing.

## 3. Surviving mutations

Each of the reviewer’s 26 edits has an a- row in oracle/mutations.tsv.
The import change is tested in reverse. The private gm_map NUL guard
is unreachable through public verification because instruction matching
fails first. test_gm_map_nul calls it directly, and the mutation harness
requires that specific failure in laser test. All other a- rows require
an actual native differential mismatch. Build failures do not qualify.

| Cases in oracle/audit.rs | Checks |
|---|---|
| Payload count, format 6, pulling, mismatched reflection | Metal room, tag, sizes and stage rules |
| NAME with a nonzero final byte, trailing byte inside list | library boundaries |
| Final equal layout, equal binding, compute outputs | Vulkan ordering and interface rules |
| Different stage limits, u32::MAX and 2^30 locations | correct limit selection and wrapping on both sides |
| Last part offset and count, only the final signature byte set | DXIL boundary and signedness checks |
| Capability 51, overlong LocalSize and unterminated entry | SPIR-V rules |

Additional mutations cover arena slots, enum conversion, trace ranges,
heap key equality and more tag and local-size limits. The original six
refused audit edits are included as well.

## 4. Quadratic scans

gm_duplicates in identities.lsrk builds a max heap of name offsets and
extracts in descending key order. Stage participates in reflection
identity. MSL names are stage independent. The source offset breaks ties
so the earliest second occurrence determines which error wins. Slots
are checked in source order. Both callers now take O(n log n) key
comparisons and four bytes per name. Small lists use a fixed stack
buffer. Larger ones reuse caller scratch.

oracle/scale.rs compares Rust and K at 2,000, 8,000 and 32,000 entries
with unique names and with a late duplicate. Each case also checks a
short loan and retry. The largest unique case took 18.14 ms in K in
the full run. See research.md for raw measurements. Additional Metal
vectors cover competing slot, function, identity and stage errors.

## 5. Field ownership and adapter

The original coverage claim for file.rs was premature. The integration
generator now discards the Field implementations, Reader, original
Writer and record macros. It asserts their absence. The recorder still
uses the original Rust codec to obtain expected bytes.

K chooses the order and layout of every Metal, Vulkan and DXIL field
in values.lsrk. The adapter exchanges typed slots with K. The slots
use offsets, separate lengths, one-based enum ordinals, eight-byte
scalars and a sentinel for absent options. Record slot indices differ
from file positions. Op 31 writes packed fields from this representation
and op 32 parses them back. Framing, order, structural checks, seals
and validation run in K. The private corruption test's Writer facade
maps K's op 33 span and minimum-size results to Rust ranges. The
test fixture supplies its own header constants for unchecked files.
oracle/value_vectors.rs compares both directions and the complete
trace against the independent Rust writer. The integration test
exercises construction, encoding, decoding and field corruption.

Rust retains the original public types and allocation of their values,
borrows names with from_utf8 at K-selected ranges, constructs MetalStage
from K indices and invokes user closures for K-requested slots. These
operations adapt Rust references and callbacks. The adapter owns no
manifest parser, layout, seal, stage search or callback order.

## 6. Evidence and limits

Op 11 now has direct true cases for capabilities 9, 4433 and 4434 and
malformed count cases. The native bridge caps output growth, rejects
oversized inputs before allocating output and propagates binding errors
as Results. All slices, including the expanded arena, must fit below
u32::MAX. Infallible Rust APIs still unwrap bridge failures. No parity
claim covers larger objects, process allocation failure or traps.
The check exercises short-loan returns. A separate Linux probe passed
read-only anonymous mappings of lengths 2^32-1 and 2^32 to the raw
decode bridge. Both returned the portable slice limit error before
output allocation. No manifest that large was processed.

The collector counts replay frames from the generated K literals and
checkpoint tests from the generated functions, and reconciles both with
the corpus and Rust chaining-state file. The sole long FIPS input runs
in segments under laser test, in one call through a higher-fuel Pilot
driver, and unsplit on native, forced ASan/UBSan and Wasm. The Pilot
count comes from the successful driver log. The independent reviewer's
full exploratory corpus was unavailable here. Its reported failures
and edits are covered by local regressions.

## Local result

[observed] The Linux x86-64 run passed 332 three-arm tests, 1,780
unsplit vectors per native, forced sanitizer and Wasm target, 105
mutations, 23 manifest tests including 691 corruptions, and 11 unit
plus 5 integration tests in bake. Lean approved 761 of 1,281 sites
on each target. The 13 coverage rows account for 2,619 newline bytes
and claim rung 3. Independent confirmation remains with the coordinator.
