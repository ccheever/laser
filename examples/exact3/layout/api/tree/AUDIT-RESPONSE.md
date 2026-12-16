# Layout API tree audit response

## Independent review of aa4e82d684

The review confirmed five complete files at rung 3 and the replayed
test file. The three partial rows remain partial. Earlier reviews
below keep their original finding numbers. Their small sweep samples
are now in oracle/audit-legacy.tsv and carry no new evidentiary weight.

### Finding 1, missing packed NaN refusal

The Rust trait overlay calls la_tree_check_request. It could not
detect M7 in the packed caller used by the transaction group. The new
nan_subtree test in oracle/trace.lsrk uses an actual insertion and
style changes. It checks the child and its parent after each edit.

| Width | Writing mode | Code |
|---|---|---|
| 1 px | Horizontal | 0 |
| NaN | Horizontal | 2, InvalidLength(NanInput) |
| NaN | Sideways | 1, unsupported writing mode |
| NaN | Horizontal | 2 |
| 1 px | Horizontal | 0 |

All three arms accepted the original and rejected the copy that returned
zero on the NaN branch. The gate repeats this fault on every run.
borrowed_views checks the separate anonymous admission, stale keys and
refusing versus valid hosts. check_lengths_request guards the no-NaN
case in the public selector independently.

### Finding 2, audit machine provisioning

The reviewer rebuilt the missing workspace. This finding required no
port change. The group builds from an archive with output outside the
source tree and with no Rust tree for the K-only step.

### Independent faults and observations

| Fault | Check |
|---|---|
| M1, count two on removal | bitmap_polls checks the shift and its credit schedule with two flags and again with one. |
| M2, marked rotation extension | rotate_span checks a marked source crossing into a third word. |
| M3, spilled insert | wire_bits checks the new word over two polls. |
| M4, group limit 128 lowered to 127 | insert_limit checks two writes for insertion before the last of 127 children. At 128 it checks the 64 and 65 split and all 129 writes. Both the focused test and the integrated Rust suite now guard this boundary. |
| M5, short detach | append_detach checks the last sibling after a middle deletion. |
| M6, second keyword counter | keyword_owner checks each counter separately and the anonymous view. |
| M7, missing NaN result | nan_subtree and the permanent fault described above. |
| M8, read past bitmap | audited_edges reads indices 63 and 64 with one word. |
| M9, child_index computed by Rust | methods.rs requires la_tree_project_index during that exact method. The negative driver also skips each binding. |

The focused M4 test and bitmap_append both passed clean and failed on
copies with the group boundary lowered and the append shortcut removed.
Both faults are permanent. oracle/bitmap.rs retains the original
200,000 decisions and adds 300,000 seeded dense and sparse cases, all
24 reported edge shapes and 52 real appends through la_tree_project_siblings.
The Rust planner comes from the pinned admission.rs. For an append
the reference is BitmapEdit::setting, as in order.rs. Each poll
compares completion, remaining words, count, writes and credit use.
All 680,331 polls matched.

### Size limits and partial work

The old raw frame confused index 0xffffffff with a text request.
windows.lsrk now translates a u64 position into one relative edge and
returns zero, one or two replacement frames. The adapter lends the top
frame and stores K's replies. Only the inline measured walk stops at
the Rust DONE_INDEX. frame_limits exercises 0xfffffffe, 0xffffffff and
0x100000000 on both raw and nested walks, including a contents push,
text suspension and pop. These are synthetic positions. No giant
sibling array was allocated. A separate host run of oracle/frames.py
compared 19 traces and 95 steps with the original Rust cursor. They all
agreed, including exhaustion and traversal of a nested contents walk.

SimpleTree insertion converts each new slot index to u32 in Rust.
One distinct parent leaves at most 2^32 minus one live children.
The count guard therefore admits every such sibling count. Retirement
now passes the existence of a tail slot to the action selector before
popping, so a table with all 2^32 slots no longer needs to narrow its
length there. State text and the flat removal journal retain the
separate limits documented in BLOCKERS.md.

The style.rs overlay also delegates the anonymous box's display and
writing to la_tree_anonymous_fields. A method probe forces that lazy
read and the fixture checks every writing mode and direction. The Rust
OnceCell still holds the typed value. See coverage.csv for the rest
of style.rs, style/state.rs and style/undo.rs.

### Sweep evidence

The earlier two-sample runs are retained with their original pins in
oracle/audit-legacy.tsv. They lack input hashes, so they contribute
nothing to the verified sweep count. The current review used
`oracle/audit.sh tree.lsrk order.lsrk bitmap.lsrk` on the K and vectors
from 65b8b23923 and `oracle/audit.sh windows.lsrk` on 96634c0052.
Each ran with seed 5, --fast, --max 40 and --jobs 2. The two stages
use committed Rust answers and the unchanged K tests in a scratch copy.

| File | Fast refusals retained | Isolated test failures | Equivalent | Total |
|---|---:|---:|---:|---:|
| tree.lsrk | 38 | 1 | 1 | 40 |
| order.lsrk | 27 | 9 | 4 | 40 |
| bitmap.lsrk | 36 | 3 | 1 | 40 |
| windows.lsrk | 38 | 2 | 0 | 40 |

The sweep commands returned 1 for the original 16 survivors, recorded
as such in oracle/audit.tsv. Ten now fail a focused test. The six
equivalent changes have a reason each in mutation-survivors.tsv.
Five order changes at lines 53, 131, 175, 209 and 225 stalled longer
traces. I terminated the affected native drivers. kmutate classified
those exits as refusals. The table excludes those five exits and
uses only their completed isolated tests. The main gate repeats all
15 isolated comparisons. It requires a passing original and a failed
test on the changed copy, with no entry errors or invalidated tests.

The input manifest covers the compiler pin and binary, the source,
the scripts, Rust answers, tests, shared and vendored K, and hashes
of the actual focused and full entries. The ledger records the changed
line, complete mutant hash and compiled test input hash for each fault.
The check reconstructs each changed file. A cached refusal counts only
when its stage still matches. Neither previous pins nor new tests
silently extend an earlier result to a different input.

## Prior reviews

## Bitmap edits and rollback timing

**Both reports, finding 1.** A clear insert can require a shift only
inside existing bitmap coverage and before the end of the child list.
The old planner returned a row for a clear insert beyond the final
word. The undo cursor interpreted that row as work even with no bit
to set and no word to shift. It yielded at zero credit.

I added the two direct tests and the public transaction before the fix
in 37c398f49. All three K engines returned failure codes 1 and 2 in
the sparse and pending tests. The public trace took four polls where
the stock implementation took three for 1 through 13 prior edits. Both
took four at 14. For 15 through 20, the adapter took five and Rust four.
With seed 0x9b709385 the independent 200,000-case comparison found
11,909 insert differences and zero removal or rotation differences.

The planner now returns the canonical empty edit for those clear
inserts. An insert of a set bit still requests work. The direct cases
include an empty bitmap at indices 0 and 57, one word at 63 and 64,
two words with 12 flags at 128, and a projected insertion before the
only child. The check compares all 20 poll counts and restored order
in oracle/adapter/chain.rs. It compares all three operations against
the unmodified private Rust planner extracted by compare_private.
All 200,000 comparisons and all 20 traces now agree.

## Previously accepted faults

**Linux finding 2.** The detach fixture compares group lengths and
ordinal write counts for a 64-child group followed by 64 children,
a 65-child group followed by 64, and a final 64-child group. M5 must
fail at exactly 64. The state writer now compares pointer values 0x9
and 0x89abcdef with Rust's formatting as well as the original values.
M9 corrupts the digit 9 and must fail. Both mutations and a past-the-end
bitmap mutation are part of the main gate. The direct limits tests
also check anonymous key masking, form feed versus vertical tab, a
word boundary, a no-op rotation and a single hex digit.

## Toolchain and portable check

**Darwin finding 2.** The group pin now follows Update 5, 91ed8193.
The gate reads the active pin and rustc version, verifies pin files
and hashes the compiler. Cargo receives CARGO_PROFILE_RELEASE_LTO=false
when preparing rlibs for bare rustc. Stock release tests retain the
workspace profile. The state vector generator checks the two lengths
before plain zip, which works on Python 3.9. Tool paths come from the
environment. The K-only build uses committed K and needs no Rust tree.
The reported Darwin SDK and linker incompatibility also affected a
one-line K test. This Linux run cannot verify that host toolchain.

## Shared base

**Darwin finding 4 and Linux finding 3.** The group keeps the legacy
path required by the other writers and replaces its contents with
the published 006 text module. Against the previous archive the new
scalar comparison failed first at U+0277, uppercase. The refreshed
copy passed all 2,224,128 mappings. The gate lists matching snapshots
and requires the newest for the local text file, the parent's table
and all five joined math modules. The parent's table already matches
006 after the merge. The separate text group supplies the full API
join and owns its own copy. See NOTES.md for the handoff.

## Runtime entry controls

**Linux finding 4 and Darwin question 1.** The old symbol test could
observe a call from an unrelated method. The new methods.rs probe
arms a fresh expectation around one Rust call and checks that the
specific binding was entered during that call. It checks the complete
LayoutTree and TreeMutations method lists against the stock sources
and omits the expected call one method at a time. In two separate
scratch overlays I restored the original Rust children and hints
implementations. The probe failed with `missing K entry for children`
and `missing K entry for hints` respectively. The original symbol
controls and uninstrumented release suites remain separate.

## Allocation, integer limits and ownership

**Darwin finding 3 and Linux finding 5.** The adapter used to allocate
56 words per slot in the whole tree. It now borrows the affected list
using a local key map, one packed ordinal and one permutation word
per child. Both representations call the same K kernels for insertion,
detachment, group repair and movement. The host writes back just the
marked ordinals. Temporary order storage scales with sibling count.
The dense path never computes a physical slot times 56.

The standalone packed session checks whether a complete row can fit
before computing its offset. One u32-sized word loan still limits
that partial implementation. The bitmap planner computes its bit
extent and ceiling divisions in u64. The u32 maximum removal count
is tested directly. The allocator splits a large free block when
there is room for another header and payload, merges adjacent free
ranges and can use a grown loan at the tail. The old allocator failed
test_la_tree_free_ranges at step 2 on every engine. First-fit search
still takes linear time in the number of free blocks.

Rust retains slot and Rc ownership in style.rs, including constructing
anonymous styles from the selected owner. K makes the LayoutTree view
decision. The transaction provider still owns saved payloads in
style/undo.rs. The state writer delegates Debug formatting for
dependencies, keyword counts, refusal, text, box style and text style.
The state coverage row stays partial for that reason.

## Additional mutation checks

The audit script uses two seeded changes per file. It joins the copy
of the changed source with the committed vectors and private boundary
tests. The 15 production files and three K adapter files are listed in
oracle/audit-legacy.tsv. Tests added for accepted changes cover checkpoint
clearing, column flags, short loans, sibling group repair, grid tracks,
import guards, keyword ownership, shared style capacity, crossing
reports and packed text. A stalled bitmap shift now fails a progress
assertion. The script also checks the projections for admission, order
and borrowed reads. See research.md for the initial failures.

The sole equivalent change in mutation-survivors.tsv relaxes a strict
comparison while inserting a released block. A live block cannot already
be in the free list on its final release. The equality case is unreachable.
The sample is bounded and does not establish exhaustive branch coverage.

## Reproduction results

The final Linux archive at a35e4eccc passed the K-only build and
full command without changing any of its 49,100 files. The 161 main
and 27 boundary checks share one trace. Direct replay entered all
349 production and 24 K adapter functions. The integrated suites passed
112 layout and 67 flex cases. The negative checks refused 32 method
omissions and 58 binding bypasses. All 29 directed changes were rejected.
The additional 36-fault sample refused 35 with zero timeouts and the
equivalence above. The later parent build at 8962c013c1 confirmed
both text copies now match snapshot 006. See REPORT.md for coverage,
limitations and combined build results.

## Third audit

The reviewer ran the public and integrated checks on Darwin. The SDK's
libm.tbd was rejected by ld64.lld even for a trivial test. This lane runs
Linux. The two new integrated guards therefore run independently of the
K test runner in adapter/negative.py. The main and limits replays still
require all three arms. No Darwin rerun is claimed.

* M6 changed a raw contents frame's starting child position. The new
  calls.rs trace exercises a flex parent, a contents wrapper with a
  single child, and visible, empty and collapsible text in both modes.
  Independently rebuilding the mutant and linking it into the stock
  adapter gave five steps and only (2,0) on "x". The reference took
  six steps and yielded (1,2147483648) before (2,0). The trace check
  rejected the mutant. The measured case stays at four steps.
* M4 moved exhaustion one turn earlier. A diagnostic-only setter seeds
  the private epoch. The reference counter uses the original Rust body.
  At MAX-2 both next values are still legal in succession. At MAX the
  panic must be "turn counter exhausted". The separately linked M4
  binary panicked at MAX-1 and was rejected. Both mutations are also
  applied directly by run_tree.py to focused K tests.
* The old adapter conversion failed at 4294967296 with TryFromIntError
  (PosOverflow) after succeeding at 4294967295. The red reproducer is
  in d19e4cdd28. The native read and cursor now retain a u64 length.
  wide.rs checks six lengths in both modes, without allocating those
  strings. The page test resumes just below 4 GiB, crosses it and reads
  the last byte. Classification and scanning lend at most 16384 bytes.
* The local compiler receipt, environment and actual laser --version
  must agree. The check no longer consults a changing coordinator file.
  Every vendored input is checked against the latest snapshot. The audit
  found no stale copy or duplicate coverage row in this group.

For the second finding the Darwin test driver sets
`CCC_OVERRIDE_OPTIONS='#x-fuse-ld=lld'` on `laser test` only. This
removes the forced lld choice from Clang's native link command so the
SDK's default linker reads libm.tbd. The compiler, C flags, sanitizers,
K inputs and Wasm build are unchanged. On Linux, Clang's -### dry run
changed from ld.lld to ld under the override. The Apple SDK remains
unverified. The test gate now also checks report version 2, the exact
entry path, complete status, no entry errors and every test status.

The additional sweep has 42 sampled changes across 21 files. Each
line in oracle/audit-legacy.tsv carries the compiler that ran it. The two
survivors in mutation-survivors.tsv are equal-value assignments or an
unreachable free-list equality. The three newly exposed behavioral
changes were refused after adding the float, orphan-walk and formatter
length tests. The last of these includes both short and excess inputs.

### Third audit verification

The Linux archive at acdaf7b59b supersedes the earlier reproduction
counts. Compiler 3214567e certified both native64 and wasm32 with
2,918 of 4,802 sites approved per target. The build ran with the Rust
tree unset. The full check reproduced the committed answers, passed
170 main and 29 limits tests on all three arms, entered 403 of 403
tracked functions and refused all 32 directed mutants. The integrated
release suites passed 112 layout and 67 flex tests. The adapter checks
refused 34 method omissions and 71 binding bypasses. The new contents
and counter traces are under contents and turn_boundaries in
evidence.json. REPORT.md gives the remaining typed storage, journal
and formatting work. The three implementation rows stay partial.
