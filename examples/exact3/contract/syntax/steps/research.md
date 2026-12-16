# Contract syntax steps experiment

## Scope and ownership

The six assigned Rust modules account for 2,181 physical lines. All six
reached rung 3. The 15 K files implement test, font and sound declarations,
all 47 Step variants, the launch predicates and the readers used by sibling
productions. K advances the cursor, allocates typed rows and lists, records
name and expression occurrences, and chooses the first failure and message.
A two-word frame with child entries replaces recursive perf parsing. JSON
has a bounded delimiter stack. The caller supplies backing slices, retries
a short loan, and owns the document lifetime. The retry test first limits
rows, then cells, then checks the result with a sufficient loan.

The adapter packs existing lexer tokens and converts K's rows back into
Rust values. It maps diagnostic IDs and applies the emitted side records.
Cargo still uses the Rust lexer, enclosing parser and downstream passes.
The token ABI requires initialized rows from the lexer, including finite
number magnitudes and valid ranges. Testing malformed UTF-8 at entry does
not establish safety for arbitrary fabricated lexer rows.

The group uses the lead's lex, tree, members and cursor join. Its four base
files match snapshot 007. None of the six modules calls exact-motion or a
third-party library directly. Local K helpers cover bytewise selection,
JSON quoting and source spelling, MIDI hex and whitespace, ordered lists,
source coordinates and diagnostics. No local dependency shim is needed.

## Evidence and limits

The 69-source standalone build certified 4,399 of 6,142 sites.
The six-module graph certified 4,393 of 6,127 sites. Respectively
1,743 and 1,734 retain runtime checks. The graph verification covers
the entry module alone, with 4,333 of 6,026 sites. The difference
between that entry and the graph total is accounted for by the five
sibling modules. Both native64 and wasm32 builds match the counts for
their own configuration. Lean checks individual sites. Equivalence
relies on the following observations.

* The stock syntax suite produced 159,284 boundary calls from 162
  producers. All 13,142 distinct inputs matched the optimized reference
  through parse_source_partial_raw. The original 676 grammar documents
  and 439 additional cases also passed parse_cst comparisons. These
  include all 256 MIDI bytes, signed history limits, status and weight
  endpoints, JSON depths 127, 128 and 129 and body lengths 65,535,
  65,536 and 65,537. Another 296 direct probes
  compare private parser answers, token position, names and expression
  ranges. The probe adds visibility in a scratch copy. Public comparisons
  link the original crate.
* Debug output alone omits internal details such as occurrence identity.
  The harness pins Rust answers and separately pins the K wire images
  from the grammar cases and direct probes after comparison. These images
  include side records, cells, status, message and progress. Their exact
  layout comes from K. The full harvested corpus runs through the native
  adapter. Only the smaller focused set is replayed on all three builds.
* Native optimization, forced ASan/UBSan and Pilot agreed on 1,651
  original and 878 supplemental call vectors, the retry check, 19 further
  checks and 36 launch tests covering 1,296 pairs. Each Wasm module
  replayed 2,530 calls including a duplicate, the same selector matrix
  for both corpora and the ABI limit checks. The matrix uses 21
  harvested keys plus boundary keys.
* Seed 1017 generated one million native document comparisons, including
  430,627 refusals, and one million UTF-8 comparisons, including 835,416
  invalid inputs. Each of the six parser operations ran at least one million times.
  The counters include completed calls that request larger loans.
  The grammar distribution is synthetic. Counts of generated documents
  say little about rare syntax.
* With all six Rust bodies replaced, the unmodified suites passed 167
  contract-syntax tests and one contract-validate test. The dependent
  suite is small. This checks the steps group in isolation. The separate
  11-group native verification joined 152 sources and certified 11,726
  of 16,674 entry-module sites. No combined Cargo result is claimed here.

## Audit of the runtime path

The single-call ABI used to reach the implementations directly through
cs_st_parse. The named step, test and font wrappers could be removed
without disturbing that path. The ABI now enters all four named
productions, including sound. In a separate native comparison,
oracle/reach.sh recorded calls to 89 of 89 group functions. It inserts
first-call logging into a disposable copy of the compiler's C output.
Every public answer in the three corpora still matched stock Rust.
That measures function entry. It does not imply full branch coverage.

The old expression preflight reserved one occurrence per token word.
A one-expression input starting at 4,294,967,294 therefore returned
status 7, although the final nonzero ID was still valid. The new
Wasm test failed on the old module with “7 !== 0”. K now checks the
counter immediately before recording an expression. The final ID
succeeds and the next request fails without publishing the suffix.
The Rust adapter restores the source expression limit panic. A
nonallocating call at the same limit can still report a syntax error.
The u32 limit is simulated by setting the counter on a real token
stream. No four-billion-element Rust allocation was attempted.

The independent audit demonstrated that an adapter entry count could
include a Rust-only return. Test-only binding hooks now count successful
returns from the actual ABI call. Changing the returned data also has to
change the answer. Each of the nine adapter substitutions first proves
answer equality and then fails on the expected missing call. Only the
negative builds compile the replaced Rust methods in the adapted crate.

Capacity and precedence probes cover state, stream shape, UTF-8,
dispatch, occurrence count and output slices. Inputs outside the
u32 slice ABI get a checked refusal. Scratch growth saturates at
the largest u32 length, including the double-sized byte loans. The host checks a packed token
count at its limit and one beyond it, plus multiplication overflow.
The syntax lexer supplies finite numeric magnitudes. These readers
use no f32 arithmetic, Unicode table of their own or platform math
requiring libm. No adapter derives a serializer or deserializer.

## Misses and authoring costs

An early adapter build exposed a malformed Clock constructor and five
calls to step_number from properties.rs. The corrected bridge forwards
the latter to operation 5. Named argument order and exclusive loans
also cost retries. Calls now follow declaration order and snapshot
s.top before editing s. Much of the K source repeats disjoint slice
arguments. Grouping loans with checked disjointness would help.

The first archived audit stopped when all 57 deliberately faulty calls
passed. The new named entry points selected their normal operation,
losing the encoded fault ID. The test transformation now forwards that
ID through each named entry and checks every injection site. The original
requirement that every seeded call fail is unchanged.

The first mutation run missed selector equality and a wrong sound
keyword. The Wasm replay now checks every selector pair and the private
probe calls sound_decl on the wrong keyword. This audit added explicit
Z, DEL and Unicode whitespace inputs. The subsequent sweep also found
the equality boundary on a full stack and a missing token-kind check
for failure names. The seven-byte MIDI example checks six and seven
slots. Quoted and unquoted failure names distinguish a string from an
identifier with the same spelling.

The updated shared replay ran on all 15 files. Of 48 sampled changes,
45 were rejected. The three equivalent survivors are documented in
mutation-survivors.tsv. Each removes an early exit immediately before
a row constructor rejects a required absent ID. The first capacity
error survives and the caller restores the cursor. The check separately
rejects a launch threshold change, 47 variant changes, ten diagnostic
changes and four boundary faults. Sampling leaves other faults unaudited.
The independent audit confirmed the six rung 3 rows. The coordinator
controls any rung 4 change.

## Per-production performance debt

The original ABI scanned the entire source and packed text for UTF-8
on every declaration, including retries. With N short top-level tests,
this does O(N²) validation work. The Rust adapter now lends immutable
strings and text assembled only from valid lexer strings to a dedicated
entry. Raw byte callers still use the checked ABI. This removes the
repeated scans for the integrated path. The grammar and the allocation
of rows remain in K.

The auditor and the new scaling run timed a single parse of N top-level
tests with one tap each. Times are milliseconds. The padded row uses
one 200,000-byte string. See oracle/growth.rs and oracle/growth.txt.

| Tests | Audit Rust | Audit adapted | New Rust | New adapted |
| ---: | ---: | ---: | ---: | ---: |
| 2,500 | 22 | 2,518 | 17.35 | 21.15 |
| 5,000 | 26 | 11,226 | 19.63 | 40.90 |
| 10,000 | 81 | 52,405 | 44.69 | 52.78 |
| 20,000 | 54 | 105,505 | 41.49 | 136.27 |
| 2,500 padded | 31 | 19,132 | 6.24 | 30.61 |

The two runs used different compiler pins and machine load varied.
The shape and the removed scan are informative. Ratios across runs
are unreliable. The adapter still pays for token packing, loan growth
and Rust value materialization. A separate auditor workload with many
JSON numbers within one test grew quadratically in both implementations.
This remains a performance debt outside the repeated UTF-8 scan.

## Baseline

The planned comparison was alternating optimized Rust and adapted K
passes over one five-step test. The workload covers size, seed, drag,
state and layout. Each child compares the full debug answers before
timing, then checks 50,000 steps over 10,000 parses. Seven sample pairs
in oracle/bench.txt give median elapsed times of 87.93 ms for Rust and
250.38 ms for K through the adapter. The ratio of medians is 2.85.
Rust ranged from 77.85 to 178.34 ms and K from 184.63 to 524.92 ms.
K was slower in all seven pairs. The large spread precludes a precise
cost estimate. The previous run measured 80.55 ms and 177.98 ms.
One test per document does little to exercise the eliminated rescans.
The adapted path pays for token packing, scratch loans and rebuilding
Rust values. This run cannot separate those costs from the K parser.

Peak process RSS from wait4 was 10,752 KiB for both paths in every pair.
The driver links both implementations and runs a common preflight.
This measurement cannot resolve per-parser allocations. These Linux
x86-64 measurements on a shared machine are a baseline for this workload.
