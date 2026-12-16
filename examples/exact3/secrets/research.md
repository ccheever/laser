# Secrets port study

## Scope

[observed] The pinned Rust crate exposes memory and file backends,
credential leases and flights, a lexical Android backup verifier, desktop
storage and a Windows backend. The experiment substitutes the K library
for selected production bodies in a scratch tree. Storage tests use
synthetic values and temporary directories. Shipping Rust and upstream
tests are unchanged. The Linux run exercises one real dependent,
exact-pkg-local-auth. The unmodified test name sets must agree.

Coverage follows the 12 paths in the assignment. Its line counts include
the terminal empty field after the last newline. A check based on physical
lines first reported desktop.rs as 752 versus 753. Splitting on newline
matches the full inventory of 7,542. A partial source row's rung describes
the substituted operations only. Test rows record integrated inputs. The
K differential functions do not reconstruct every OS observation.

## Compiler and dependencies

[observed] The current compiler and Rust versions are captured by
check.sh in evidence.json. No secrets hit appeared in SILENT-FINDINGS.md
or STALE-BASE.tsv. The implementation joins contain no eq_at calls, f32
calculations, i64 slices or duplicate declarations. Joined K is checked
with Lean on native64 and wasm32. The new compiler also rejects unresolved
names. The largest fixed array in the replay is 4,096 bytes and the
largest implementation arrays are smaller. Wasm tests run in Node.

The arena budget disagreement at byte nine was real on the original
compiler. The same regression now requires refusal on every arm and on
Wasm. A second regression checks rollback after a 1,024-byte spill.
The memory suite can now build on Wasm with its local arenas, while the
cross-call native owner still requires a separate build. The private
SecSpot, SecRow and owner methods share declarations in a fixed join.

The three vendored grants files supply validation, integer emission,
quoted strings and SHA-256. Each matched its original at Laser
286e1814e by byte comparison. The newer grants checkout changed helper
dependencies, parse offsets on refusals and visibility. The port keeps
its original grants revision. It uses the incremental hash interface. The earlier directory and line_hash examples
served as patterns. No missing Exact3 crate was reimplemented locally.
Base 007 radix and ignore are copied unchanged. The check compares them
against the newest published snapshot. Fields, slot and journal are
local schema code. The Android verifier is also local.

## Ownership and error paths

[observed] The session owns sorted rows and packed bytes. It reserves
both tails before moving live data and rolls back the unpublished row
when byte reservation fails. Lookups use binary search. Updates can move
a linear suffix. A test-only vector holds instrumented fixture keys for
the original linear control walk. K returns the positions probed on
each lookup, including output sizing. The adapter charges those actual
comparisons to the upstream counters. Its unsafe Send implementation
depends on exclusive ownership and no borrowed pointer surviving a call.

Memory writes request the lock before permitting access, release it
before a reentrant callback, and request it again after permission.
A refused predicate wins even when the callback changes lock state.
Lease attempts precede deadline checks. K selects success, propagation,
busy or sleep from the host completions. The host supplies the clock,
performs mutex and descriptor operations and releases Rust guards.

Ordinary staging and OAuth use explicit request loops. A refused write
remains refused on discard failure. A failed directory sync after
installation reports unknown durability. The directory protocol retains
the first observation through the locked inspection. It refuses an
exposed pinned directory, only removes an empty unpinned one and checks
the replacement before publication. Host code still walks links and
checks platform metadata. The private request numbers in the file
fixtures come from inspected Rust ordering. Public outcomes, visible
staging, predicates, file modes, inode changes and post-write reads come
from the Rust harness. These are weaker evidence than a full syscall
trace. A mode 0400 open produced Permission denied before metadata
inspection. Its direct mode decision is exercised privately.

The desktop fallback checks the scoped target and probe before routing.
A locked store never authorizes fallback. The K slot reader validates
the checksum over ordered entries. It now heapsorts row offsets with the
input position as a tie breaker and collapses duplicate keys, retaining
the last value. A single edit may shift a suffix. Unknown fields use
base_ignore and a local arena for deeply nested containers. This removes
the prior 128-level rejection. The generator includes 512 nested pairs
and invalid UTF-8 in ignored strings. K validates known string fields.

A directory lock covers publication. K drives temporary collisions, mode
setting, writing, sync, rename, audit append and directory sync. A failed
second symlink check leaves the temporary behind as in the reference.
The independent publication probe fills all 64 temporary names and
checks their original contents. It then forces an audit failure with
a directory at the journal path and checks that the installed value
remains readable. The next successful change records sequence two.

## Strength of the comparison

[observed] Fixed vectors include the test name literals, seeded names,
all nine raw Android XML fixtures, sequence and checksum examples,
corruption, lease and cleanup decisions. The release generator adds
one million seeded iterations. For names, Android backup and scoped
targets it calls the original Rust public functions. It compares the
terminal path component to Rust Path and the revision rule to Rust u64
parsing and prefix matching. For the journal it decodes public events
with serde in the oracle. For slots the harness compiles the unmodified
private definition and hash methods extracted from desktop.rs. The
production K build does not need that Rust definition. Each iteration
compares acceptance and returned data, including checksummed bytes on
successful edits. The input seed and iteration count come from the run.
Generated comparisons exercise the native release ABI. Only the fixed
suite is run under all three K execution modes and Wasm.

[limit] The generator cannot establish full diagnostics. In particular
the corrupt journal reason still differs from serde. The malformed
journal test compares refusal, not the detailed public text. SecretScope
and FallbackJournalEvent retain public serde traits. See BLOCKERS.md for
the file-by-file boundaries. The slot ABI uses u32 lengths.
K counts exact escaped key and value bytes, adds the input length and
128 bytes of framing, then caps the buffer size at the ABI maximum.
Two K arenas hold decoded bytes and three u32 offsets per observed
pair. An insertion can add a triple. See BLOCKERS.md for untested sizes.
The host may parse the selected slot twice. No concurrency proof or
resource erasure guarantee follows from Lean or the tests.

[observed] The runner logs each adapter binding call in the scratch test
build. It reruns a test using the binding with the actual call replaced
by an early error. It then runs a separate trial that changes an
actual successful response. Both require markers and a failing test.
The static inventory remains required if an adapter call disappears.
Unmodified differential tests also run unchanged in the mutation builds.
The mutation harness clones only the affected functions and callers
and requires a failure name for every fault. This avoids compiling
the entire crate separately for each seeded mutation under heavy disk
load. These controls are independent of the kmutate command.

## Reproduction notes

[observed] An earlier direct rustc harness failed with E0514 and E0463.
The isolated Cargo manifest now links a path dependency. The runner
places generated bindings under the supplied target directory. It
selects rust-lld from the active rustc host triple when available.
A first benchmark invocation shadowed the target directory with a
target name and raised TypeError. The loop now has a separate arch
variable. The mutation batch initially matched the literal in both
code and an expected string. Replacement is now restricted to one
implementation function. No expected byte or test assertion is changed.

The original baseline in oracle/baseline.txt ranged from 3.025 to
3.064 ms for Rust and 0.911 to 0.956 ms for K with 2,356 KiB of
combined peak RSS. The checksum compares the acceptance bits of both
predicates. Rust constructs and drops diagnostic strings while K returns
codes. The workload says little about file operations or error formatting.
Peak RSS is combined for the measured process. Timing on this shared
machine does not establish a shipping advantage.

## Reverification after the compiler updates

The first overlay smoke run stopped after 45 cases to run the complete
gate. Two earlier checks were interrupted when the harness and compiler
changed. Their counts are excluded. The previous Linux run with the
earlier compiler also encountered an npm updater lookup, recorded in
REPORT.md. Subsequent npm runs use offline mode and disable the updater.

The active check runs Cargo with --show-output so a runtime binding
trace can be associated with a particular test. The adapter is prepared
in the scratch tree. The ordinary case inventory is collected before
adding the publication and two public contract probes. The skip runs may
use either inventory. A rejected skip requires the specific marker,
a failed test and the test executable's failure status.

Additional sampled mutations uncovered a missing check of the Android
error projections, an unobserved comparison index, an incomplete XML
attribute list and the second inspection of a pinned, missing directory.
The new tests inspect the reason bytes, comparison index and untouched
tail, missing attributes and second inspection error respectively.

The final sampled mutation of fields.lsrk initially accepted a malformed
ignored value without advancing the parse position. The slot tests now
exercise cursor preservation on two refusals and advancement on success.
After adding these regressions, kmutate rejected both sampled faults
in each of twelve modules. The owner check compiles the native session
and runs the operations extracted from memory_vectors.lsrk. types.lsrk
contains declarations only. lib.lsrk rejected 39 of 40. The remaining
comparison is equivalent at exactly 10 ms, as documented in
mutation-survivors.tsv. Sampling does not prove boundary coverage.

Run kmutate from this directory after sourcing the environment. Use
`kmutate lib.lsrk --root . --run 'python3 oracle/mutate.py lib'` for the
40-fault run. For a two-fault sample use --max 2 with the appropriate
file and group. The files group covers file, directory, oauth and host.
The slot group covers slot, journal and fields. Other group names are
the file stems. Use `python3 oracle/mutate_owner.py` for owner.lsrk.
Those earlier runs used 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039.
Raw results are in oracle/kmutate-lib.tsv and oracle/kmutate-sample.tsv.
The current compiler reran the default 40 trials on android, desktop,
memory and slot with the commands above, allowing 3,800 seconds per
trial. Their results in oracle/kmutate-audit.tsv replace the earlier
two-fault samples for those four files. The audit response accounts
for every survivor and the growth loop that failed to terminate.

## Paired run on the current compiler

Eight alternating release samples of 80,000 names each returned
checksum 130000 in both implementations. Through check.sh bench the
median was 4.999 ms in Rust and 1.624 ms in K. The paired executable reported
24,444 KiB peak RSS. A direct launch of that executable reported 4.946 ms
and 1.614 ms respectively and 2,356 KiB peak RSS. The high-water mark
depends on the launcher. Neither number measures an isolated K
allocation. See oracle/final-bench.txt and oracle/direct-bench.txt.
The original measurements are retained in oracle/baseline.txt.

## Update 6

The previous full run finished all seven replay groups and the original
Rust test inventory. The shared toolchain was replaced while the adapted
tests were running. I stopped that test process. Cargo reported
`error: test failed, to rerun pass -p exact-secrets --lib` and
`signal: 15, SIGTERM: termination signal`. The runner checks the compiler
modification time and rejects mixed runs. A new run uses byte-checked
copies of the active compiler and Lean checker in scratch. Its two
Rust suites run concurrently in separate test processes with four
test threads each. Each has fresh temporary directories. The skip gate
uses at most three test processes and requires the same failure marker
and result as before. The gates still run every original case.

The source join keeps private types in one place and links the owner
methods with their executable helpers. The new compiler's borrowed
arena, record import and named function parameters do not provide a
persistent Wasm owner, arbitrary serde callers or platform descriptors.
The six repro files were checked again. Both tool diagnostics in
BLOCKERS.md remain unchanged.

### Binding coverage

The first Update 6 run passed the 89 original test names in both trees,
then failed with
`AssertionError: ('unreached K adapter calls', ['sec_platform'])`.
Linux unit tests use the private constructor to exercise the file
store. A separate public OAuth constructor probe now runs against both
the original and the adapted crate. It checks success on Linux and
refusal on targets that require protected storage.

The desktop symlink case returned from the Rust open helper before K
saw either slot. The adapter now passes the open and metadata facts
to sec_open_read. Its K result selects an absent slot, a symlink
refusal, propagation of the OS error, rejection of a nonregular entry
or reading an ordinary file. A Rust fixture checks missing, symlink
and directory entries, including the refused target's path and unchanged
contents. The mode and descriptor operations still belong to the host.

## Update 7 and independent audit

The new runner checks status, file identity, completion, case count and
entry errors in the version-two test report. Only the intended negative
batch may fail. This caught a malformed mutation with an incorrect named
argument (`[LSR0109] named argument cursand`). I fixed the replacement
to edit the Boolean operator only. A desktop mutation initially survived
because step 11 returned 12 under both programs. The added step 10
distinguishes them. The first scratch file fixture failed with E0599
until the appended module imported CredentialLease. The upstream source
stays intact. The current runner requires Rust to regenerate this group
on both Unix hosts.

[observed] The original duplicate-empty-pair regression reported
`FAIL test_sec_duplicate_empty_pair: pilot=Ok(0)` with both native
arms also returning zero. The corrected run passed 1/1 on all three.
An empty key and value consumed no decoded bytes, so the sort could
lose input order. A reserved byte now separates consecutive pairs.
A dedicated negative test removes the increment. The seeded generator
also inserts an obsolete empty pair before the same key. See
AUDIT-RESPONSE.md for the audit inputs and macOS caveat.

## Baseline before the ownership pass

The final check on 3214567e passed all seven groups. The checks used
toolchain 1.100.1 and seed 193545481182957. The release comparison
completed 1,000,000 iterations. Lean approved 612 sites on both targets,
leaving 326 residual checks on each. The native owner added 20 approved
and 49 residual. Neither build assumes that a residual check succeeds.

| Group | Rust vectors | Private cases | Rejected faults |
|---|---:|---:|---:|
| Errors | 9 | 1 | 5 |
| Slot and journal | 25 | 6 | 17 |
| Files | 7 | 9 | 37 |
| Android | 24 | 3 | 13 |
| Desktop | 21 | 3 | 13 |
| Names | 71 | 0 | 2 |
| Memory | 2 | 6 | 11 |
| Total | 159 | 28 | 98 |

All 187 cases passed in each of native optimized, native sanitized,
Pilot and Node Wasm runs. Tests rejected all 53 skipped bindings and
all 53 altered successful replies. The control that discarded a K result
detected the early error but missed the changed reply, as expected.
The original and adapted inventories had identical names. The 83
unit cases plus three seeded cases passed in both trees. Of these,
85 emitted a direct trace in the adapted log. The remaining test
runs a child process and captures its output. Running the same binary
with EXACT_TEST_RELATIVE_SECRET_STORE=1 and EXACT_K_TRACE=1 on the
relative-root case with --exact and --show-output passed and recorded
780 calls to 22 distinct K bindings. The desktop symlink test recorded
two calls to sec_open_read. In exact-pkg-local-auth all three tests
passed in both trees. Only strong_class3_local_auth_pairs_with_scoped_secret_keep
exercised this dependency. The other two cases supply no K evidence.

## Ownership pass after Update 7

The new baseline reproduced the earlier evidence byte for byte on
3214567e. All 187 cases, 98 fixed faults, 53 pairs of binding faults
and the two 89-case inventories matched. The release comparison ran
1,000,000 iterations on each of the eight original entries.

K now classifies the result of a directory inspection, decides which
history to record, checks the pinned identity and requests repair.
It formats a birth timestamp using two limbs for the full nanosecond
range and handles backup suffixes, marker contents and child filtering.
Rust supplies filesystem metadata, performs ACL and descriptor calls,
handles error recovery and protects permission anchors.

Each generated control caller consumes K's answer, omits the call or
discards a successful answer. The last two return the reference answer
for the same fixture. projections.tsv includes hand projections of the
private actions as well as public Rust outcomes. These controls exercise
the detector separately. The actual linked tests must also catch both
faults in each instrumented binding. The three file-entry variants
remain an additional test of a modified adapter body.

The directory run used 3214567e49a7c269f30b969994aa3e2fde1541a2. It compared 1,000,000
iterations per generator with seed 193545481182957. The entry list was
name, app_name, named, target, prune, backup, next, slot, stamp, marker, populated, aside. All 209 cases (179 Rust vectors)
passed on Pilot, optimized and sanitized native, and Node Wasm.
The fixed mutation batches rejected 104 faults. Both trees passed
the same 86 secrets and 3 local-auth tests. The adapted build also
passed 3 probes. All 58 required bindings had a failing skip and a
failing successful-value change in those suites. The separate compiled
control callers rejected 58 omitted calls and 58 ignored results.

### Desktop

K grows the slot index when it receives an entry. Insertion borrows
the key and value separately from the decoded input. Sizing counts
actual escapes and saturates at the ABI limit. The Linux adapter lends
a window for K to find a full journal line and uses another window for
the next line. K formats publication names and component and file errors.
The release comparison used 2,500 iterations while editing. The component
error is compared to SecretScope and the temporary name to Rust's
format expression.

The initial 40-fault sample missed slot.lsrk lines 58, 170, 225 and
324. test_sec_slot_edges covers shared prefixes, missing or zero-padded
numbers, a missing map after the digest and output exhaustion. The
repeat refused all 40 at the fast stage. The older audit's equivalent
EOF mutation at line 201 now corresponds to line 206. Its old raw
counts are historical.

### File ancestry

SecTrail retains links and parent detours in separate arenas of SecHop
records. A SecNode holds the device and index. Rust supplies each path,
target and identity from the OS. K compares replayed components online
and reports equality after the walk. The comparison uses Rust's derived
equality on the two unmodified types in the oracle. Generated paths
include non-UTF-8 bytes. The reduced comparison ran 2,500 iterations.
All 17 fixed tests passed on the four engines. All six fixed mutations
were caught. The 40-link case initially failed in Node because memory
growth detached the old view. The runner now reacquires it after calls.

The first sweep missed the length check and equality at the largest
u32 offset. A widened sum and synthetic length cases cover both. The
second missed a separator push failure. A one-byte arena now exercises
it. The final 40-fault sample had no survivors.

### Library

The XML scanner now allocates and releases its own comment workspace.
The existing short-destination guard remains a private test. All 29
cases passed on all four engines. The 14 fixed mutations failed as
required. The reduced release comparison ran 2,500 iterations and the
unmodified Android configuration test passed. An unmatched end tag
and an empty modern rule after a valid legacy exclusion escaped the
first sample. The depth and precedence test caught both. The next
40-fault sweep had no survivors.

### OAuth

SecHeld owns the lease binding and pending-discard flag. No host borrow
survives into a permit callback. A fresh session is dropped on failed
retention. A separate SecTrail keeps the selected flight entries until
the OS work finishes. The candidate names come from directory reads
and K selects them. The files remain pinned and locked by the host.

The first focused overlay build failed with
`error[E0433]: cannot find type Cell in this scope` in oauth/tests.rs
at 465. The test uses the parent import. Restoring a test-only import
kept the upstream code intact. Eighteen selected Linux tests and the
seeded Android test passed. Each of the nine new bindings after the
directory checkpoint showed a failing skip and altered answer on
that subset. The unlink retry test also passed separately.

The first lease sweep missed eight changes involving allocation,
the exact error status, the u32 boundary and repeated state reads.
Follow-up samples each missed one change, first skipping the size
guard and then reducing the owner's maximum by one. Tests now
exercise a smaller supplied capacity and the same maximum used by
the owner. The final sample refused 40 of 40. The 2,500-iteration
comparison and all seven fixed cases passed. The fault batch rejected
five changes.

## Integrated ownership results

The final run used 3214567e49a7c269f30b969994aa3e2fde1541a2. It compared 1,000,000
iterations per generator with seed 193545481182957. The entries were
name, app_name, named, target, prune, backup, next, slot, stamp, marker,
populated, aside, line, slot_text, traversal and held_marker.
All 238 cases (196 Rust vectors)
passed on Pilot, optimized and sanitized native, and Node Wasm.
The fixed mutation batches rejected 120 faults. Both trees passed
the same 86 secrets and 3 local-auth tests. The adapted build also
passed 3 probes. All 66 required bindings had a failing skip and a
failing successful-value change in those suites. The separate compiled
control callers rejected 66 omitted calls and 66 ignored results.

| Final group | Rust vectors | Private cases | Fixed faults rejected |
|---|---:|---:|---:|
| errors | 9 | 1 | 5 |
| slot | 25 | 9 | 21 |
| files | 7 | 9 | 37 |
| lease_state | 4 | 3 | 5 |
| trail | 13 | 4 | 6 |
| inspection | 20 | 2 | 6 |
| android | 24 | 5 | 14 |
| desktop | 21 | 3 | 13 |
| names | 71 | 0 | 2 |
| memory | 2 | 6 | 11 |
| Total | 196 | 42 | 120 |
