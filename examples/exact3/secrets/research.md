# Secrets port study

[observed] The Rust rule rejects all-period names before checking an app's
first byte. The vendored grants text module already does this. The first
71 pairs in oracle/names_vectors.lsrk include literal arguments from six test files,
length boundaries and LCG-generated names. Both mutations changed results.
The first direct rustc experiment hit E0514 then E0463 with the workspace's
toolchain and dependency layout. The standalone Cargo harness links the
unchanged crate. Clang requested wasm-ld-21 and reported posix_spawn failure.
check.sh gives the installed rust-lld this driver name in scratch.

[observed] The memory slice replaces both maps and the flight set with
persistent K arenas. Allocation precedes publication and failed growth
pops unpublished rows. Reads do binary search and trace probes. The
instrumented Rust keys exist only for test insertion and the seeded
linear walk. Test lookups charge each K comparison through RecordName.
Host mutexes, deadlines, callbacks and Drop still bridge the Rust API.
The scratch overlay passed 83 + 3 tests. Local auth passed 3 tests but
still used the Rust desktop path at this checkpoint.

[observed] The budget repro in oracle/limit.lsrk disagrees at byte nine.
The separate 1024-byte spill case passes. The Wasm emitter lacks LaserArena.
dc92ac9b's record imports cannot express private SecSpot with a bool or
carry an arena across calls. Keep one joined declaration. Splitting growth
from shifting and binding field loop limits made Lean verification succeed.

[observed] oracle/baseline.txt contains eight alternating pairs for 80,000
names per sample. Rust ranged from 3.025 to 3.064 ms and K from 0.911 to
0.956 ms. Peak RSS was 2,356 KiB for the combined process. K returned
codes while Rust built and dropped errors. This measures classification
only. It does not establish full error or shipping parity.

[observed] The integrated desktop path now passes the three real local-auth
tests and six desktop tests. An overly broad substitution removed declarations
(E0432) in the initial overlay. Restricting the replacement to the original
impl fixed the build. K validates and percent-encodes the target, refuses
locked probes, hashes domain-separated slot bytes and plain target bytes,
and selects the highest verified sequence. Rust still serializes, owns
the fallback map and executes platform operations. Synthetic torn slots
and the unmodified checksum assertion exercise both digest paths.

[observed] All nine raw strings were harvested from tests/seeded.rs.
The single-pass depth scan after comment stripping also matched ten
additional cases including duplicate attributes and quoted delimiters.
One temporary slice of input length replaces the Rust tag lists. K
checks UTF-8 before scanning. Rust supplies that temporary loan.

[observed] Both ordinary and leased writes now run a K request loop.
Failure before install triggers cleanup. Failure confirming an installed
entry returns unknown durability. A denied write preserves refusal even
if unlink fails. The lease still keeps pending unlink state in a Rust
Cell. OAuth compares the marker on the host, drives its replacement
and permit order in K, and uses K to parse older flight revisions.

[observed] The file harness captures public outcomes, visible staging,
predicate counts, file modes, old inodes, superseded flights and reads after
commit or refusal. The intermediate private request numbers are expectations
from source inspection, not syscall traces. A 0400 leaf failed to open
with Permission denied before metadata inspection. Keep the direct 0400
decision in the private tests. The platform suite and both file suites
exercise many more host-only branches than the differential replay.

[observed] Twelve slot cases matched optimized Rust, including the exact
slot and journal bytes for seven updates, escaped keys, corruption and a
malformed integer. The desktop writer now borrows workspace for decoded
bytes, a sorted index and output. K computes the new sequence, modifies
the map, verifies the digest and emits the record. The host offers space
for maximal escaping and currently parses the winning slot twice. This
cost is unmeasured. The grants codec provides the integer writer and JSON
unquoter. Base snapshot 001 has no JSON schema support. This parser
accepts the three named fields in any order. It lacks serde's tolerance
for unknown fields and array representations. Those are compatibility gaps.

[observed] The follow-up implements positional structs, skipped nested
values, duplicate rejection and journal decoding. The two compatibility
gaps identified above passed targeted regressions. Unknown-field skipping
is bounded to 128 nested containers. Exact serde syntax error strings and
larger nesting remain unverified. K also handles the file activation log,
the writable reopen policy, pinned directory admission and mode repair.

[observed] K chooses lease acquisition and marker validation order, including
the second parent check, identity mismatch, post-cleanup sync and deferred
pin publication. Host calls return early on OS failure and RAII releases
temporary descriptors. The file harness reads the marker and checks the
absolute path. The decimal boundary probe is a private fixture, since inode
numbers differ on each run. The public error strings and prefix selection
now come from K. Rust keeps the static projections needed for &'static str.
The stock and adapted Cargo runs matched the same 89 Linux test names.

## Final Linux boundary

[observed] The preceding notes are chronological. The current K code
also selects the OAuth platform response, constructs flight names,
checks the reopened flight identity before pruning, decides discard
retry, rejects terminal parent components, sequences ancestry checks,
deduplicates synced ancestor keys and drives Unix scope checks.
Rust retains the real lock, directory, link trace, callback and pin
lifetimes. A Table can move exclusively between threads. The adapter's
unsafe Send assertion depends on generated sessions retaining no loans
and having no thread-affine resources. The test-only probe vector mirrors
instrumented fixture inserts and their linear control walk. The K binary
search returns actual probed indices, including the sizing pass.

[observed] Linux desktop slot replacement now uses sec_commit. The
request carries the attempt number. The host supplies pid, a per-store
atomic nonce and file descriptors. A collision advances the attempt.
The 64th collision preserves prior files. A chmod, write, file sync or
rename failure requests unlink while preserving the original error.
A failed second symlink check leaves the temporary behind, matching the
Rust control flow. Once renamed, a failed audit append cannot roll back
the slot. The publication probe fills the candidate namespace and then
uses a directory at the audit path to force that failure. It checks the
published value, removes the obstruction and sees sequence 2 on retry.
The separate probe is excluded from the upstream test totals.

### Dependencies and tooling

[observed] The grants text, codec and sha256 sources under vendor/grants
compare byte-for-byte with their checkout counterparts. No local port of
a missing Exact3 dependency was needed. Base snapshot 001 did not supply
the typed slot or event codecs. Local helpers in fields, slot and journal
implement the schema, JSON output, field dispatch, map editing and record
validation using grants primitives. The Android scanner is local.
Directory and line_hash were patterns only. No shared examples were
changed. The scratch manifest still declares unused dependencies such
as sha2 and exact-grants, so Cargo warns on the adapted build.

[observed] The later compiler pin permits some public record imports.
A bool field still fails the import probe in BLOCKERS.md. The join
retains one private declaration and permits arena arguments. The
small-arena discrepancy and missing Wasm emission reproduced again.
A private spill test covers rollback when a real growth request fails.
Native production arenas have no configured byte budget.

### Limits of the evidence

[observed] The differential suite harvests name literals and raw backup
fixtures and reconstructs selected public operations against the pinned
crate. Its test count is per K test function. One function can contain
many operations. It is not an exhaustive extraction of every fixture,
OS schedule, cancellation or error. The six test files stay in Rust.
Only the Linux Cargo comparison exercises the full set enabled here.
Mutations are targeted examples. They do not establish sensitivity to
every implementation change. Lean counts concern checked sites under
entry assumptions. They do not prove system calls, adapter behavior,
resource erasure, timing, concurrency or semantic equivalence.

[observed] A record update can shift a linear suffix despite logarithmic
lookup. Portable slot operations borrow a decoded buffer, an index and
up to six times the input plus 128 bytes for escaped output. The adapter
rejects larger workspaces than its signed 32-bit bound. Provisioning can
still fail earlier. Neither large allocations nor exact malformed-input
diagnostics have exhaustive coverage. Platform limits and retained Rust
work are itemized in BLOCKERS.md. No adoption decision follows.

## Final measurement and inventory

[observed] All 12 coverage paths, kinds and counts match BRIEF.md.
The initial physical-line assertion failed on desktop.rs (752 versus
753). The inventory counts the terminal empty line of every file.
Splitting on newline reproduces all 7,542 listed lines.

[observed] On compiler dc92ac9b, 149 vector functions and nine private
cases passed on optimized native, ASan/UBSan and Pilot. All 58 seeded
mutations caused failed tests. Node ran 154 portable cases. Lean approved
510 sites with 230 residual on each portable target and 19 with 50
residual in the native owner. The original and adapted inventories
matched 86 crate and three exact-pkg-local-auth tests. The separate
publication probe passed in both.

[observed] The final repeat in oracle/final-bench.txt ranged from 4.836
to 5.077 ms for Rust and 1.581 to 1.677 ms for K. Peak combined RSS
was 2,324 KiB. Both were slower than the first sample set. All eight
checksums still matched. Shared-host noise and differing error allocation
make a speedup claim inappropriate.
