# Receipt projection study

The component boundary uses the shared K tree digest and snapshot 007
digest and text. The adapter will lend a byte buffer for length framing,
release it after hashing and retain the 64-byte result. The original
streams the length and bytes into sha2. The K loan adds one allocation.
The host still owns the decision to publish a passing receipt. No code
from piece-table is called by the two Rust modules.

The test oracle adds a test to a disposable library root and calls the
unchanged private receipt module. The three Laser arms compare actual
digest text with the recorded Rust answers. The Wasm driver separately
checks that short loans publish nothing, including a one-byte shortfall.
The seeded change replaces the single part length with zero. A Lean build
alone cannot distinguish that empty message from the intended one.

The ordered projections use the reservation discipline of directory.lsrk
and layout_graph.lsrk. No tree implementation is copied from either.
The source path assertion in key_compatibility.rs covers the Rust sources,
so the adapter must leave those files available to include_str!. It cannot
establish compatibility of the K code by hashing those Rust files.

In seven alternating pairs of 60,000 calls (oracle/bench.csv), median
time was 8.18 ms for release Rust and 37.22 ms for K including its ABI
and UTF-8 validation. Peak RSS via wait4 was 15,892,480 bytes in every
process, consistent with an inherited launcher high water mark. That
measurement cannot resolve the extra K loan. The slowest and fastest
pairs differ substantially. This gives no reason to replace shipping Rust.

## Keys, control paths and history

The native parser comparison uses the pinned cargo_packages,
option_values and partial functions. history_ref runs the original
History::load against a process double and records old-object reads.
It omits serde derives. The one-million-case generator for each parser
passed. It composes quoted commands, segment separators, option forms,
empty names, multibyte paths, malformed records, duplicate diffs,
deletions and first-parent log fragments. These are correlated seeded
cases. The histories are short. Empty and invalid replies have separate
state tests. The control map imports shared/unit_controls.lsrk and
borrows catalog counts. The first adapter built the TOML projections, supplied old and new
readings and materialized maps for Rust consumers.

The fixed suite passed 190 tests on each arm. It includes 40 components,
54 qualification, key and tool contracts, 91 grammar cases and five
projection and state tests. The last five are K-only and cannot establish
agreement with an independent caller. See oracle/grammar.tsv and
oracle/contract.json. Fields in contract.json come from Rust.

## Input selection and controls

The directory matcher for candidate names is narrower than inventory's
under predicate. An empty prefix in the pinned range scan reads the
empty path and paths starting with slash. Inventory under accepts every
path for an empty directory. Using under for both jobs would change
which link targets could be fingerprinted. Candidate membership and
reading therefore remain distinct. Sorting the multiset of declarations
also differs from deduplicating command package names.

The receipt part strings have two nested Rust Debug layers. Ordinary
entries first format a pair of object ID and mode. Projected entries
instead carry optional readings. A missing worktree reading cannot
satisfy a link even if the index contains the right file. K emits all
ordinary parts before the link records. The pinned input_parts writer
in oracle/generated.py receives materialized pairs and link maps.
Nine vectors exercise absent and excluded readings, resolution errors,
non-regular modes, escaped text, and targets before or after a link.
The inventory Debug writer and scalar ranges are private, so parts.lsrk
uses a prefixed copy. Each check rebuilds the character table with the
pinned compiler and compares it to the committed K constant.

The base-side listing skips non-control paths before validating header
width. Missing tabs still fail. The additional one million native listing
cases exercise these orders and non-ASCII separators. The fixed corpus
now comprises 40 component digests, 54 contracts, 91 grammar vectors,
37 listing calls, nine input writer cases and 13 private tests. The 244
cases passed on native O3, sanitized native, Pilot and Wasm. The production
archive and production Wasm each have 742 Lean approvals and 516 residual
sites. The native generated comparison ran four million cases in total.

## Evidence limits

Twenty-five individual calls in generated bindings were replaced with
default answers in the scratch harness, one per execution. The four
adapter contracts refused all 25. These probes exercise some lower
level entries directly. They show sensitivity to early returns. They
cannot prove a Rust caller never recomputes a result, that the entire
crate is in K, or that the serde schemas agree. The compatibility
source test continues to hash the pinned Rust sources. A changed K
body needs an independent vector or fault control.

A preliminary sweep of 40 mutations each on the first versions of key,
lookup and cargo produced 12, eight and five survivors. This led to
tests for short output loans, odd and invalid map rows, reverse lexical
order, quote-only package names and separator bounds. Overflow guards
in framing near 2^32 remain untested at full capacity. The initial
sweeps are discovery runs in scratch/discovery and are excluded from
current evidence. The recorded sweep samples eight mutations per file
on the joined program. A high count of refused mutations does not
demonstrate that all the earlier survivors were killed.

## Earlier integration run

The pin registers 41 tests in the four files. A literal attribute count
also sees a fixture program inside a string. Checking all names found
the initially missing hourly::receipt_audit module. The first saved run
combined the main test invocation and the hourly audit on each stable
binary. Fresh checks use a single filter list containing both.

The stock run passed 39 of 41 cases. Rebuilding into the same Cargo
target unlinked the stock executable during the tool version test.
The unread prose fixture exceeded its 60000 ms budget with 62310 ms.
Both passed individually on the preserved binary. In an earlier partial
adapter the dependency fixture took 104227 ms and the ignored link
case failed at the rustc version probe. In that adapter the
main 40 cases and separate audit all passed. None of the fixture
timeouts or budgets were changed. The earlier stock comparison recorded both
failures under their original names even after the successful retries.

Only receipts.rs and receipt_audit.rs count as replayed. The source
guard hashes Rust text, and the budget and measure fixtures can run
without entering the receipt module. Their successful execution is
recorded without assigning a rung to the containing test files.
The review and integration limits are in NOTES.md.

The two failing cases on the earlier adapter also passed together on
an isolated rerun. The latest result used a separate stable executable.
The tests that concern controls should be rerun with the units, checks,
inventory and gate adapters in one indexed checkout. Selection, table
rendering and the durable envelope can still change there.

## First nine files' sampled mutations

On compiler 3214567e, kmutate tried eight changes per implementation
fragment in a disposable join. The first 244-test Wasm replay rejected
67 of the 72. The five surviving edits are preserved in the raw TSVs.
The subsequent 36 checks in oracle/edges.js rejected the other five
when applied individually. They exercise the non-fingerprint source
bit, the exact 65535-unit bound, a short diagnostic loan with space for
only the prefix, a fourth ls-tree field followed by whitespace and a
three-element target lookup. The last case forces the rightward step
in binary search. The component fault runs independently. A complete
resweep uses the same vectors, pin and source hashes as evidence.json.

## Named timing controls

The old adapter projected every partial input twice per unit even
when the two object and mode pairs matched. It also unpacked the K hit
words into a BTreeMap. The new planner loads the shared catalog and
skips both callbacks on equal entries. The selector loads the original
projection once and answers both named queries in changed-path order.
The Rust overlay keeps the byte loans and performs the reading callbacks.
The K arenas are temporary. The host still allocates a byte matrix
of changed paths times one plus the catalog width for decisions.
Large matrices, aggregate text and the shared 65535 limits still need
paging. No timing or memory improvement is inferred from the earlier
component benchmark.

The stock capture uses six widths (0, 1, 2, 63, 64 and 65) and six
paths per width. It records the actual gate indices, hourly reasons and
widening decisions. The extra eight K tests include the six settings
rows, invalid widths, catalog and span refusals, malformed UTF-8,
unchanged pairs and a short output loan. The seeded native comparison
uses the pinned changed_readers body and two select expressions with
generated reading callbacks. One million generated inputs matched
across the three calls. These inputs do not exercise TOML parsing.

Five contracts rejected 27 skipped calls and 27 discarded answers.
Changing requests to skips, flipping a stored bit or inverting the
widening answer after the respective K call also changed the captured
selection. This tests the consumer independently of status and length
checks. The existing legacy table test supplies its own literal to an
independent Rust walk. The fixture adapter preserves the original
literal for that reference only. The gate path has no map conversion.
The new file's eight sampled mutations were all refused on Wasm.
The original nine-file sweep is checked against its own ordered sources,
tests and compiler hash. The earlier results are preserved separately.

The named map by itself cannot establish full receipt parity. The
published catalog has text and list spans but lacks the retained table
readers and complete object store required by Inputs::reading. The
other integration needs and host limits are in NOTES.md.

The full receipts check at compiler 3214567e passed. Each Lean build
had 1,008 approvals and 667 residual sites. All 252 tests passed on
each of native O3, ASan/UBSan, Pilot and Wasm. The exact set of 41
assigned tests passed on both stock Rust and the adapter in single
invocations without retries. Stock took 1,756.93 seconds and the
adapter took 1,770.22 seconds. The binaries ran concurrently with two
test threads apiece on the shared host. These elapsed times include
the fixtures' Git and Cargo work and cannot isolate control map costs.
See evidence.json for the commands, counts and names. Earlier failures
above belong to the prior run.
