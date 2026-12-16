# Replay audit response

## Review of 31a620780c

The reviewer found no differing answer in the unchanged port across
42 hand cases and 1,200,000 generated capsule texts. The reviewer
confirmed text, rule, cause and refusal. The other three implementation
claims retain their earlier evidence. This round did not include a new
full review of keeper, search or the example.

### F1. Stale contacts provider

I reproduced the unedited stop in oracle/providers.py at the comparison
of vendor/core/events/contacts.lsrk with game/core/events/contacts.lsrk.
Commit 280764053b copies the provider with the row API introduced at
2b71811ebc. Replay had no call to any of the three removed functions.
All 28 files pass the strict check, including the four base files at 007.
The standalone build checks the same files without a Rust source tree.

### F2. Leading plus and overlapping separators

Commit c6432d97b5 adds 19 Rust token vectors. Eight replace the arguments
line of the decoded legacy fixture before calling Capsule::from_text.
They retain the spelling, acceptance, decoded bytes or error code.
They cover ordinary hex, plus in different byte positions, misplaced
and doubled signs, a bad digit and a short token. Eleven bodies compare
the frame count with Rust's nonoverlapping string matches, including
empty, absent, adjacent and overlapping separators.

* M3 disables the leading plus in a hex pair. Both +b000000 and 0b0000+0
  decode to the original four bytes. The new token batch passes unchanged
  and fails with M3. The generated comparison is also rebuilt with a new
  native K library, bindings and overlay. Each of those two arguments
  succeeds normally and yields E0952 with M3. The regular generated
  comparison fails on unhex("+f") with the same refusal.
* M5 advances two bytes after a three-byte separator. Rust counts two
  frames for `a ; ; b` and three for `a ;  ; b`. The mutant miscounts
  the first. Testing this before event parsing prevents a later refusal
  from hiding the error.

The check runs each mutation against the entire 83-batch three-arm
suite and requires test_gr_token_0 to fail. See audit_mutations and
generated_plus_control in [evidence](evidence.json). M1, M2, M4 and
M6 through M10 already failed the reviewer's line, token, field and
pause batches. There was no production text change.

### Review observations and remaining work

The call-site pattern catches a literal discarded result. A different
fallback can still make a visible K call. The separate reviewed-source
check pins every generated Rust body, the example and binding wrapper,
and the stock controls require an observed call from each selected test.
The text bridges still take valid Rust strings. No 4 GiB loan was tried.
The public binary and text limits precede narrowing into K slices.

The partial codec now gives K a reusable page of part rows and the
header table for the whole decode. Tests check page boundaries, retained
offsets and the first malformed row. The overlay uses those spans into
the original input. Rust still constructs the public typed header, event
and record objects. No partial or untouched row was promoted.

### Independent samples

All 40 text mutations failed the fast vector comparison. The first
codec sample missed three faults. A K test now rejects a repeated hash
within one tick and accepts it on the following tick. A separate native
ABI test reaches the size gate inside gr_next at 16 MiB and one byte
over it. It also requires a contract violation for an empty part window,
an undersized header table or an out-of-range starting offset. This
second stage runs on the unmodified library in check.sh and on any codec
mutation accepted by the vector stage during sampling. The rerun refused
all 40 codec mutations, 38 in the fast stage and two in the ABI check.
The 640 lines for unchanged files retain their original pins.

### Verification at 2d95baad7e

The unedited check passed in a clean archive with both lane variables
unset. All 145 crate files were unchanged. The evidence records the two
83-batch failures, the rebuilt comparator and the new codec contracts.
All 184 targeted edits were rejected. Replay and scenario passed in
release and debug, and the two-contact library passed 99 tests. All
188 skipped calls and all 188 stock substitutions failed their checks.
The [research log](research.md) gives the full counts and limitations.

## State after the previous three reviews

The following review sections preserve the scope and counts at their
respective revisions. The [current evidence](evidence.json) supersedes
those counts. Text now reaches rung 3 with K cursor state, framing,
budgets and field encoding. The core inspector now reads saves in the
capsule, codec and history paths. Those three files still retain live or
typed Rust objects. See [the research log](research.md) for the ownership
changes, generated inspection cases and independent samples.

That check verified 231 call sites. It rejected 187 early returns,
187 substitutions from successful stock runs, four private text bypasses,
the discarded equality result, both altered frame comparisons and three
altered text answers. Stock substitutions reuse one compiled test suite
per profile. The source review guard separately pins the generated
overlay and the Rust wrapper and driver.

## Third review at 549c1a092

The review verified six implementation rows and fourteen test files with
gaps. The nine partial and five untouched rows keep their prior status.
The reviewer found no wrong output or trap on the tested inputs, including
76 edge probes and a million generated token reads.

### F1. The integration checkout failed the provider check

The four base files under snapshot 007 have the same bytes as their 006
counterparts. I copied them from 007, updated the build list and refreshed
core/events/state.lsrk and data/{codec,types}.lsrk from e8e8008207.
[The provider check](oracle/providers.py) compares every one of the 20
copies against this checkout. It still requires both the newest base
directory and byte identity. Both the Rust-free and full checks run it
before verification. No stale-copy warning can pass in place of a match.

### G1. The discarded equality result

[The caller check](oracle/adapter/callers.py) still matches the per-function
call inventory. It now also rejects the audit's exact discarded-call
mutation with a Rust comparison in its place. The check reproduces that
edit in memory on every integration run. A syntactic check alone cannot
prove use of a successful answer.

[Two runtime controls](oracle/adapter/controls.py) therefore find the
original equal_save_difference_contains_only_changed_player_frames
acceptance test in the libtest trace. They rerun it twice. After the
actual K call returns successfully, the instrumented binding forces the
answer to true or false. Both runs must reach that injection, fail an
assertion and report a failed test. A Rust-only comparison would return
the expected one changed frame per side regardless of the forced answer
and fail this guard. These runs supplement the early-return controls.

### G2. Native test linking on the review host

The reviewer reproduced the SDK architecture error in ld64.lld 21 even
for a one-line K test. This lane runs Linux x86-64. I could not reproduce
the macOS SDK environment here. [The full check](oracle/check.py) now
starts Rust integration before the Wasm and native tests and waits for
the integration result even on a linker failure. A link failure still
fails the command. The version 2 JSON report must contain the exact
suite path, all expected tests, all three arms, and a complete entry.
A targeted mutation must fail a test in the selected family. A timeout
or rejected file cannot count as a mutation rejection.

### Search mutations B and H

Both differences preserve the answer for reachable searches. For B,
when cadence equals the remaining distance, both limits are the end.
For H, the gap is at most the integer quotient of the range by the
positive cadence. The product fits even at the last u64 tick. See
[the equivalence ledger](mutation-survivors.tsv). The search batch
now exercises tails of 2, 3 and 4 at cadence 3 and the last two valid
gaps for a span of u64::MAX. [Two targeted changes](oracle/mutations.tsv)
shorten a limit and replace the product with a sum to check those results.
The other seven review mutations already failed on the reviewed source.

### Frame decoding and remaining ownership

[The K reader](payload.lsrk) now fills caller-lent records for all eight
event tags, including optional second-contact input. It selects error
types and offsets, preserves both axis bit patterns, checks the final
cursor and returns the continuation between windows. The capsule gate,
derived list and deliberately trusting debug reader have distinct count
policies. [The adapter](oracle/adapter/payload.rs) projects those records
and byte spans into the Rust types consumed by callers. History and text
use this same reader. Rust still owns header decoding, typed encoding,
the public object graph and live Sim effects. These rows remain partial.

The new [stock vectors](oracle/payload.rs) cover valid events and invalid
lengths, text, flags, tags, truncation and trailing bytes. The K suite also
checks slot errors and cursor movement across windows. A separate
[million-frame comparison](oracle/generated.rs) checks re-encoded bytes
or the exact typed Data refusal against the original Rust implementation.
The private ABI remains bounded by u32 slices. The public capsule readers
apply the smaller byte and text limits before lending those slices. No
4 GiB allocation was tested.

The [mutation sample](oracle/independent.tsv) retains prior outcomes for
unchanged files with their [compiler pins](oracle/sweep-pins.tsv). Two
pins on one row identify a sweep that spanned a compiler update. Search
and payload have fresh samples on 3214567e. The records-only types file
has no implementation to mutate.

### Clean run at 68255b5bc5

The Linux run used compiler 3214567e and empty output and cache
directories. All 117 archived replay files retained their SHA-256
checksums. Both targets had 1,749 Lean approvals and 1,056 residual
checks. All 1,682 Rust vectors matched and all 72 batches passed on
the three native test arms and Wasm. Each of 144 targeted mutations
failed its selected batch. The current independent sample rejected
636 of 640 changes with four documented equivalents.

Replay and scenario passed 101 and 61 tests in release and 147 and 68
in debug. The two-contact library passed 99 tests. Of 142 replay cases,
140 reached a substantive K export. The guard measured 208 call sites
and rejected 170 early returns, four private text substitutions, the
discarded comparison and both forced answers. See [the evidence](evidence.json)
for commands, hashes, controls, reader counts and the per-test traces.

## Earlier reviews


The reports examined the same replay sources at f871cbfb and 513a16a27.
The findings below use the later report's numbers unless explicitly
identified as earlier. The crate remains partial. See [coverage.csv](coverage.csv)
for Rust owners and [evidence.json](evidence.json) for the actual run.

## F1 in both reports and earlier F4 — pending inputs and providers

I added the count-one event with a trailing byte, the truncated second
event and the count-three truncated list to the Rust oracle. The K tests
failed in the pending batch before the provider refresh. A separate
leading-plus radix case failed in the radix batch. Both passed after
updating the two queue files and the four base files. Both delivery
settings now return the invalid-buffer sentinel on all three malformed
buffers. Well-formed reserved messages still produce 760 or 761.

[The provider check](oracle/providers.py) compares every file used by
the join against this checkout, requires the newest numbered base
snapshot and prints all byte-identical matches. It runs even for the
Rust-free build. The generated driver feeds a million lists directly to
the gate in each delivery mode. Its independent answer comes from Rust
decoding the entire list before checking reserved topics. The overlay's
typed input alone could never expose malformed trailing bytes.

## F2 in both reports, K and M3 — escaped text

K now identifies E0954 and E0955, returns the valid prefix length and
invalid sequence length, and distinguishes invalid digits from broken
UTF-8 in each hex pair. This includes errors in the decoded name, with
positions in the decoded bytes. The adapter transfers the selected
fields. Constructing a String from an invalid K success fails the check.
Rust cannot convert such a success back to the expected refusal.

The token tests cover valid escapes, incomplete sequences, one to
three invalid bytes, a split scalar, invalid hex, a leading plus and
the reported %ff and %fFA inputs. Targeted mutations remove each check
and change the diagnostic fields. The generated driver compares a
million inputs each to unhex and unname, including the complete error
Fragment and public text. It also compares the public binary and text
readers on one million inputs apiece.

## F3 in both reports — shared K exports

The old per-export trace could miss a Rust implementation of hex when
name still called gr_escape. The same applied to unname and unhex.
The harness now compiles a separate test access function into disposable
copies of stock and overlay sources. For every invocation it measures
the successful K calls on that thread between entry and return. It also
substitutes the reference answer in four negative processes. Each must
fail for the named missing call. The source [manifest](oracle/required-callers.tsv)
checks individual caller and callee counts in the constructed overlay.
It complements the existing runtime controls that return early from
each observed K export. No test files in the Cargo runs are edited.

## F4 and earlier F5 — accepted mutations

* B now fails the structure test. The generated B12 regression appends
  a required crash marker and one optional pending frame to the legacy
  fixture, then tries a second pending frame. It reseals both versions.
  One succeeds and the duplicate must match Rust's complete refusal.
* D and M6 now fail the structure test. It exercises pending tick equality
  and the immediately preceding tick, plus 16 and 17 bytes for one event.
  The overlay calls gr_frame_open. The additional gr_frame_data checks
  run in K differential tests. Rust still decodes typed InputEvent values.
* M1 lost its duplicate length predicate. The shared gr_binary_gate has
  exact and over-limit tests. The generated public comparison supplies a
  sealed 16 MiB capsule and then adds a byte.
* M10 now fails the spill batch on equality. The pinned history.rs defines
  SPILL_BYTES as 1 << 20 (1 MiB). The 16 MiB limit applies to capsules.
* J is equivalent because a positive cadence and the interval count
  bound the product by the tick range. [The ledger](mutation-survivors.tsv)
  records the argument. The other reported mutations were already refused.

## F5 — Wasm link

The portable build passes [a freestanding memmove](oracle/wasm.c) as a
Wasm shim. It handles overlap in either direction with volatile byte
accesses. A link failure or a failed Node assertion stops the check.
The audit machine's wasm-ld-18 error was an undefined memmove symbol.
My Linux environment uses the rust-lld fallback with Clang 21. I have
no independent LLD 18 or macOS result.

## Other observations

Enum discovery now uses the shared balanced tree with six lent words
per entry. Fingerprint lookup in gr_print uses binary search on triples
in gr_name_order order. The enum directory and name tests compare the
resulting positions and values with the Rust vectors.

The public binary and text readers test their u64 lengths before
borrowing input, including a synthetic 2^32 length. The Vec sink now
lends bounded windows. The generated comparison crosses windows, tests
EOF and uses offsets through u64::MAX. Other in-memory projections
still require individual slices and counts to fit the u32 ABI. I did
not allocate a 4 GiB object. This remains a host limitation outside the
protocol-bounded readers.

A recorded K export establishes only the call that ran. The per-file
inventory separates directly observed exports from helpers without a
direct integration trace. Rust still decodes typed frame payloads in
the codec, history and text bridges. These three rows remain partial.

## Additional independent mutations

I ran kmutate for every implementation file with seed 1 and the default
40 faults. The command joined the K copy under test and executed its
reachable committed vector batches. Four text survivors led to checks
for the exact rate limit, a bare crash marker, a short frame and a blank
first line. The event sample added scalar-leaf state, last-node width,
variant kind, invalid label bytes and same-id fingerprint lookups.

After rechecking the changed cases, 596 of 600 mutations failed. The
four equivalent changes are the kind-five return in cause, tag ordering
in events, an EOF read in history and a copied flag in recorder. Each
has a line in the equivalence ledger. For the two less-than operators
on events line 275 I separately ran both changes. Only the tag change
is equivalent. One capsule timeout was rerun and rejected. The final
[table](oracle/independent.tsv) includes the rerun outcomes.

The final integration merge also updated the data codec, sorting loop
and shape traversal. The Rust-free and full runs both use those copies.
Private GcSim lifetime and checkpoint helpers exist in core/history.
Replay still needs live game save and counter access, and cannot use
those private helpers with the Rust simulation.
