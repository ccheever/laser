# GPU manifest audit response

The first two reviews covered 310118ca and ff3c572c. The follow-up
also addresses the coordinator's narrow verify.rs check. The new
runs were on Linux x86-64. The exact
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
operations adapt Rust references and callbacks. For values above the
arena threshold Rust iterates the borrowed objects, calls K's stage,
location and name predicates, and copies the reflection key into new
Metal values. K controls digest traversal, field widths and hashing.

## 6. Evidence and limits

Op 11 now has direct true cases for capabilities 9, 4433 and 4434 and
malformed count cases. The native bridge caps output growth, rejects
oversized inputs before allocating output and propagates binding errors
as Results. All slices, including the expanded arena, must fit below
u32::MAX. Fallible typed calls check arena size before allocation.
The single-loan codec and verification paths still have a size limit.
Streaming now handles hashes, checksum, F16 scans, typed digests,
large projection queries and construction. Size callbacks use bounded
groups. See oracle/chunks.rs for comparisons around the split points.
Infallible APIs assume each bounded call succeeds. No parity claim
covers larger whole manifests, process allocation failure or traps.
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

## 7. Pinned Debug escapes

The old literal failed 19 new comparisons against rustc 1.100.1,
including the reviewer's U+0558 and U+3164 cases. I regenerated
GM_ESCAPES in quote.lsrk using oracle/printable.rs under the pin. The
check compares the full literal and then compares K and Rust outputs
for every Unicode scalar through both entry-map and library messages.
The verify.rs row includes quote.lsrk and library.lsrk.

## 8. Reproduction and evidence

The earlier check stopped at the table comparison, and using a guessed
release/deps path missed the pinned Cargo artifacts. oracle/link.py
now takes library paths from each Cargo JSON stream, including the
Pilot and benchmark builds. The check enforces the Rust toolchain file
and records the actual rustc version, K_PIN, Exact3 pin, host, corpus
and joined-source hashes. I merged origin/port/exact3 and reran on
the compiler from update 3. A standalone archive built without a Rust
tree. I did not run macOS locally.

## 9. Missed mutations and narrow follow-up

Each archived mutant is linked with runner.rs. It runs compare.rs,
scale.rs, typed.rs and exported K boundary probes. An unchanged archive
also has to pass the same runner. The three round-two mutations and two
additional Metal mutations are in oracle/mutations.tsv.

- n-escape-last-range reaches the final range in both quoted messages.
- n-stack-heap-256 and n-heap-loan exercise 255, 256 and 257 names,
  exact and short buffers, and a duplicate at the end.
- m-sizes-self-field asks for slot 30 before the sizes buffer is bound.
  Rust requires the unbound-buffer diagnostic.
- m-maxima-slot-254 uses a buffer limit of 255 and resealed records
  with the maximum correctly recorded as 254 and incorrectly as 30.

The additional kmutate campaign sampled every file in order. See
mutation-survivors.tsv for the regression or equivalence reasoning
per survivor. Timeouts are separate from refusals. The integration
control disables all generated gm_ bindings, requires test failures,
then restores the bridge and runs the manifest and dependent suites.
There is no serde codec in the adapter. oracle/generated.rs compares
values and error text on seven seeded million-input runs.

## 10. Timing

The older 46% difference was one measurement. The reviewer's two
runs and the new three pairs in research.md show substantial variation.
The benchmark still includes conversion and host allocation. No
fixed slowdown or peak-memory improvement is claimed.

## Current result

The Linux x86-64 run used Laser 2f0700f0c59dbe568fb89bcc0548a577065dcede and
rustc 1.100.1 (20ddd0171 2026-11-25). Exact3 was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
All 13 rows reached rung 3, covering 9 source files (1,809 lines)
and 4 replayed test files (810 lines), 2,619 lines total.
No partial files and no rung 4 claim.

- Lean approved 810/1,342 sites for native64 and
  810/1,342 for wasm32. Residual checks stay enabled.
- 1,915 vectors matched on native, forced ASan/UBSan and Wasm.
  All 344 three-arm tests passed, including 1,914 replay frames and
  123 SHA checkpoints. Pilot also passed the unsplit million-byte case.
- Both diagnostics matched over 1,112,064 Unicode scalars each.
  All 7,000,000 generated comparisons, 87 chunk comparisons
  and 12 scale cases passed.
- The check rejected 110 named mutations, including the five new
  audit regressions. All 5 private bridge tests passed.
- Skipping 11 generated K bindings caused 23 test failures.
  Stock and restored K-backed runs passed 23 manifest tests each
  including 691 refused corruptions. The bake dependent passed
  11 unit and 5 integration tests.
