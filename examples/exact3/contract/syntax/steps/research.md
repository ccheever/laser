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
files match snapshot 006. None of the six modules calls exact-motion or a
third-party library directly. Local K helpers cover bytewise selection,
JSON quoting and source spelling, MIDI hex and whitespace, ordered lists,
source coordinates and diagnostics. No local dependency shim is needed.

## Evidence and limits

Both native64 and wasm32 builds of the 63-source join and its nine-record
import variant reported 4,214 of 5,896 sites certified. The remaining
1,682 sites retain runtime checks, including bounds on variable-size
stack slices. Lean checks individual sites. Equivalence relies on the
following comparisons.

* The stock syntax suite produced 159,284 boundary calls from 162
  producers. All 13,142 distinct inputs matched the optimized reference
  through parse_source_partial_raw. There were 676 additional grammar
  documents, also checked with parse_cst. Cases include depth 127, 128
  and 129 and lengths 65,535, 65,536 and 65,537. Another 296 direct probes
  compare private parser answers, token position, names and expression
  ranges. The probe adds visibility in a scratch copy. Public comparisons
  link the original crate.
* Debug output alone omits internal details such as occurrence identity.
  The harness pins Rust answers and separately pins the K wire images
  from the grammar cases and direct probes after comparison. These images
  include side records, cells, status, message and progress. Their exact
  layout comes from K. The full harvested corpus runs through the native
  adapter. Only the smaller focused set is replayed on all three builds.
* Native optimization, forced ASan/UBSan and Pilot agreed on 1,651 distinct
  recorded calls, the retry check and 36 launch tests covering 1,296 pairs.
  Each Wasm module replayed all 1,652 calls including a duplicate and all
  1,296 pairs. The launch matrix uses 21 harvested keys plus boundary keys.
* Seed 1017 generated one million native document comparisons, including
  430,627 refusals, and one million UTF-8 comparisons, including 835,416
  invalid inputs. Each of the six parser operations ran one million times.
  The grammar distribution is synthetic. Counts of generated documents
  say little about rare syntax.
* With all six Rust bodies replaced, the unmodified suites passed 167
  contract-syntax tests and one contract-validate test. The dependent
  suite is small. This checks the steps group in isolation. The separate
  nine-group native verification joined 120 sources and certified 8,587
  of 12,798 sites. No combined Cargo result is claimed here.

## Misses and authoring costs

An early adapter build exposed a malformed Clock constructor and five
calls to step_number from properties.rs. The corrected bridge forwards
the latter to operation 5. Named argument order and exclusive loans
also cost retries. Calls now follow declaration order and snapshot
s.top before editing s. Much of the K source repeats disjoint slice
arguments. Grouping loans with checked disjointness would help.

The first mutation run missed selector equality and a wrong sound
keyword. The Wasm replay now checks every selector pair and the private
probe calls sound_decl on the wrong keyword. The final kmutate sample
covers all 15 files with 16 trials. Fifteen changes were refused. One
redundant post-list error check survived in gestures.lsrk. Removing it
leaves the first failure intact and a required missing handle still
prevents publication. See mutation-survivors.tsv. The tests also rejected
one launch threshold change, 47 variant changes, ten diagnostic changes
and nine adapter skips. This sample leaves other fault sites unaudited.
No independent review or rung 4 is claimed.

## Baseline

The planned comparison was alternating optimized Rust and adapted K
passes over one five-step test. The workload covers size, seed, drag,
state and layout. Each child compares the full debug answers before
timing, then checks 50,000 steps over 10,000 parses. Seven sample pairs
in oracle/bench.txt give median elapsed times of 93.37 ms for Rust and
184.61 ms for K through the adapter. The ratio of medians is 1.98.
The adapted path pays for token packing, scratch loans and rebuilding
Rust values. This run cannot separate those costs from the K parser.

Peak process RSS from wait4 was 10,752 KiB for both paths in every pair.
The driver links both implementations and runs a common preflight.
This measurement cannot resolve per-parser allocations. These Linux
x86-64 measurements on a shared machine are a baseline for this workload.
