# Filesystem audit response

## Round 2 on e81dce2573

The reviewer confirmed the six [coverage rows](coverage.csv) with gaps
in the evidence. The five surviving mutations changed K's behavior.
The unmodified implementation gave Rust's answer on the audit inputs.
The fixes strengthen the harness and replay. No row advanced.

### F1. Darwin stopped at harvest

[The API probe](oracle/probes.rs) restores permissions before checking
the search-only ancestor result. Linux must still succeed. On Darwin,
a denial must be PermissionDenied. The probe records its errno and
message or the successfully read names. The [integration script](oracle/integrate.sh)
compares the two traces byte for byte on the same host.

[Fixture verification](oracle/fixtures.py) checks the ordered stock
requests, including lock context, and interned payloads on both hosts.
Linux also checks the entire committed Linux snapshot. A volume can
fold the Kelvin sign or long s into a protected name. A put can
therefore return different answers and leave different files on APFS.
On both platforms [vectors.py](oracle/vectors.py) recreates the actual
stock image, compares K's complete answer and resulting image against
the local Rust run, and emits the kernel replies for three-arm replay.
The committed Linux receipts still run under Wasm and kmutate.

The [ordered-walk comparison](oracle/pins.rs) uses a UTF-8 suffix on
macOS because APFS rejects raw 0xff. The portable K tests still cover
that byte. The benchmark reads BSD time's resident bytes on Darwin and
GNU time's KiB on Linux. [The driver](oracle/check.py) now compares
the supplied compiler's full git identity with K_PIN, checks the
generated header and checks the executable again at the end. Moving
the coordinator's separate pin file cannot invalidate a matching
compiler. All eight vendor files match base snapshot 007.

[observed] The local run used Linux x86-64. A synthetic change to
the folded-spelling outcomes passed the Darwin fixture projection.
A changed request was rejected. This checks only the fixture guard.
A live rerun of the revised harness on macOS remains unverified.

### F2. A completed call could hide a discarded result

A [test-only wrapper](oracle/witness.c) perturbs the callback path and
terminal return after invoking K in a dedicated one-file walk.
[The public caller](oracle/challenge.rs) prints the path, leaf and OS
error it actually sees. [The gate](oracle/witness.py) requires both
perturbations as well as all 26 ordinary entry observations. Only the
dedicated call uses the perturbations. Ordinary comparisons still
require Rust's exact results.

[The negative control](oracle/bypass.py) now passes a no-op callback
to the real K visitor, discards its result and executes the original
Rust traversal. It must pass the unchanged suite, produce the exact
stock trace and reach all entries. The challenge must then catch it.
[observed] The ordinary adapter exposed both altered outputs. The
substitution returned the unaltered spelling and success. The gate
rejected it. The earlier substitution that omits K entirely still
fails for missing entry 14. The challenge covers the visitor outputs.
The other entry counters by themselves establish execution only.

### F3. Callback errors and Finder metadata

[visit_tests.lsrk](visit_tests.lsrk) completes the same operation 19
with success and callback error 9000. It checks the borrowed parent,
path, leaf, completion position and terminal error. A second test
presents a regular file, FIFO and directory with the same name
`.DS_Store`. The visitor must skip, refuse with the precise diagnostic
and descend, respectively. The [named faults](oracle/mutations.tsv)
`cb-swallow` and `ds-fifo` failed these tests.

### F4. Host constants in replay

`test_fs_stat_flags` inspects the actual pending fstatat request with
both platform settings. It checks 32 on Darwin and 256 on Linux,
then returns a link and a regular-file mode independently. The
`mac-nofollow` edit from 32 to 16 failed on Linux in all three K arms.

### F5. Count words and page equality

`test_fs_inventory_words` resumes capture at EOF just below, at and
above both 2³¹ and 2³². It reads back both words together. The
synthetic cursor checks storage of the count. The sparse-file scale
case separately checks a complete live digest. `test_fs_page_equal`
checks 54, 55 and 56 against a 55-byte budget, zero and u64::MAX.
[observed] `inv-high` returned a wrong count and `page-sat` trapped
on underflow. Both failed. The original code passed both tests.

### F6 and F7. Compiler patterns and earlier cost finding

The reviewer found no new defect in these areas. The seeded decoder
comparison, decoy keys, large inputs, bounded visitor batches, live
inventory and Wasm replay remain in the gate. The adapter supplies the
OS operations, line transport, caller closures and physical storage.
K selects effects, applies their results, allocates spans and controls
cleanup. The u32 storage limit and lack of an NT host remain. See
[research.md](research.md) and [evidence.json](evidence.json).

### Round 2 results

[observed] The check on e81dce2573 used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25). Exact3 remained at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The eight vendor files match snapshot 007. Native Lean certified
2,100 of 2,829 sites with 729 checks remaining. Wasm certified 2,114
of 2,875 with 761 remaining. The two import builds certified 119 of
169 for the ordered walk and 13 of 43 for the bounded Directory.

The Rust reference passed 18 tests and the harvest passed 22.
The guard matched 112 decisions. The 173 stable snapshots and five
fatal requests matched. Five racing inputs had stable fixtures.
Optimized native, ASan/UBSan and Pilot each passed 241 tests. Node
ran 63 Wasm tests and 178 receipts. The import clients passed five
ordered walk tests and four bounded walk cases. The live comparisons
matched 514 ordered completions and 39 bounded batches. Three decoder
entries matched one million inputs each. All 846 process checks and
21 scale comparisons matched.

All 46 named mutations were rejected. The new kmutate sweep refused
118 of 120 across directory, inventory and visit with two equivalent
edits and zero timeouts. One earlier equivalent edit was checked
separately. The 13 files retained at 335a4d4504ee account for 443
seeded, 433 refused and ten equivalents, with five additional edits
rechecked separately on that pin. The ordered walk retains its
3214567e49a7 run at 6c405ff2b5 with 39 of 40 rejected and one
equivalent overwrite. The adapter passed 19 tests and
matched 18 direct observations. The witness observed 26 entries,
verified the two visitor outputs and rejected all 28 bypasses.

The full check exited 1. Only the two contract commands failed,
each with exit 101. The adapter passed 2,274, failed 117 and ignored 4.
Stock passed 2,274, failed 117 and ignored 4.
The same 117 test names failed with each backend.
Rung 3 remains blocked. Shipping Rust remains in place.

## Round 1

The independent review confirmed the Unix visitor at rung 2 and
identified gaps in cost and evidence. The port keeps the same six
[coverage rows](coverage.csv). The audit did not establish a wrong
filesystem answer on the inputs that completed.

## F1. Repeated work during traversal and reads

* [Directory enumeration](directory.lsrk) appends offsets to a K arena.
  It performs one heap sort of the current suffix after the stream
  closes. The old implementation inserted each entry into its sorted
  position again after each host operation. The new `fs_pump` advances
  reads and directory streams from their last completion. K checks
  lengths, UTF-8, dot entries, quota and room for the next operation.
* [The visitor](visit.lsrk) saves frames, sorted name offsets and
  unpublished results in the byte loan. A K cursor in the session
  resumes the active leaf. A child frame records where its parent
  resumes. The JSON arena is built from completed leaves. Already
  ordered object keys append directly. The original visitor, refusal,
  cancellation and cleanup probes still run.
* [Inventory](inventory.lsrk) carries the SHA-256 chaining words, partial
  block, completion offset and u64 count across reads. Each file uses
  a reusable 64 KiB window. [The recorder](oracle/vectors.py) marks
  writes to this window. [Replay](oracle/replay.lsrk) reenters K at
  the corresponding log offsets so K consumes each block before reuse.
  A synthetic interrupted inventory read initially failed all three K
  builds. Rust's inventory propagates that error. The implementation
  now does too. The separate read-to-end operation retries it.
* [Get](codec.lsrk) waits for the closes before encoding. It expands
  from the last block toward the first, using a 4 KiB scratch block
  and the original read buffer. K chooses the next byte-loan capacity.
  The host resizes its physical backing store.

[The scale check](oracle/scale.py) compares byte-for-byte CLI replies
for 500 through 4,000 files, nested names, a page, a listing, reads
on both sides of 64 KiB and a sparse 4 GiB plus one byte inventory.
Measurements include process startup. A separate local comparison on
random 16, 64 and 256 MiB reads hashed both output streams. All three
pairs matched. See [measurements and remaining costs](research.md).
The check has no relative speed requirement.

## F2. The Rust visitor could replace K undetected

[Integration](oracle/integrate.sh) links [test wrappers](oracle/witness.c)
at the generated ABI boundary. Each wrapper records the operation
number after a successful ABI return with a completed result, including
a filesystem refusal. A suspension alone earns nothing. The
[gate](oracle/witness.py) requires all twenty API operations, a CLI
line and the mode selector.

[The negative control](oracle/bypass.py) substitutes the exact
`visit_files` source from the reference tree in the disposable adapter.
It requires the original tests to pass, compares the public trace with
stock, and requires the same gate to reject precisely missing entry 14.
This is in addition to the early-return and mode controls. The adapter
source is restored before the dependent runs. The entry check demonstrates
that each operation ran during the suite. The K-only differential and
mutations independently test what each body computes.

## F3. Concurrent creation and race counts

`test_fs_mkdir_race` in [api_tests.lsrk](api_tests.lsrk) supplies
ENOENT, EEXIST and a successful reopen. It verifies the intermediate
open request and returned descriptor. Substituting errno 18 for 17
must propagate the error without a third operation. The
[mutation list](oracle/mutations.tsv) includes the auditor's edit.

The original directory-swap test still runs live. The harness no longer
reports a count of unpaired race observations. It verifies every
distinct racing request against the set harvested on stable fixtures.
Only those stable outcomes are replayed. Scheduling across independent
racing processes is unconstrained.

## F4. Three surviving boundary edits

| Mutation | Test and observations |
|---|---|
| eintr-retry | `test_fs_interrupted` checks the remaining count and offset after a short read, retry on 4, completion, and propagation of 5. |
| size-sign | `test_fs_signed_size` accepts the largest signed size and checks the public invalid-size text for the next bit pattern. |
| join-wrap | `test_fs_join_overflow` uses length headers summing to 2³². The result must be a capacity refusal before either span is copied. Ordinary joins and exact allocation boundaries also run. |

All four previously accepted K edits are explicit three-build negative
controls. [Additional probes](audit_tests.lsrk) cover partial writes,
identity and token changes, temporary-file cleanup, stream aliases,
invalid indexes, quota, JSON diagnostics, short loans, callback
arguments, stream continuation, hash padding and session publication.
[The copy runner](oracle/km.py) runs kmutate on every local implementation
in [order](order), including the declarations file. Each trial builds
the joined copy and checks its ABI against private tests, a direct
response and committed receipts. [The equivalence list](mutation-survivors.tsv)
records the source location, edit and reason. Earlier equivalent edits
outside the current sample are also executed separately. A timeout,
unknown survivor or missing results file fails the gate.

## F5. Compiler-dependent patterns

`test_fs_decoy_keys` exercises the parameter needle in field lookup.
It checks equal-length unequal keys and values. The scale inputs also
include decoys and names with common prefixes. The source join rejects
duplicate declarations. The current compiler rejects undeclared calls.
No local floating arithmetic or signed 64-bit slice is involved. Node
runs the committed receipts and private tests with a 2 MiB Wasm stack.
Clang 18 initially failed to resolve memmove for the new checkpoint
copies. The Wasm build now requests bulk memory through a local
[compiler wrapper](oracle/wasm-cc.py).

## F6. Integration and scope

The eight vendor files are byte-checked against the latest published
snapshot, 006. K source, tests and data build without the Exact3 Rust
tree. The live Linux shim supplies individual OS operations, physical
storage, arbitrary caller callbacks and ABI conversion. Update 6
function parameters require known, noncapturing K targets. The public
Rust callbacks remain external effects. K decides when to invoke them,
what to pass and how to unwind on error.

The [evidence](evidence.json) includes the complete dependent runs
and differences in failure names. A matching failure set cannot
establish rung 3. Large single loans and aggregate outputs remain
limited by u32. Darwin is unverified. The two NT files are platform
implementations and require a Windows runner. The repository-wide npm
check runs separately from the crate check.

## Clean checkout results

The native differential passed 224 tests on optimized, forced-check
sanitizer and Pilot builds. K matched 846 process executions and
21 scale cases. Each generated decoder entry matched on
1,000,000 inputs including errors. The refusals numbered
615,549 for JSON, 689,280 for indexes and 448,258 for Base64.
The check covered 5 distinct racing inputs on stable fixtures.

All 30 named mutations failed the targeted tests. Of
480 kmutate edits across 13 implementation files, 469 were refused
and 11 were equivalent with zero timeouts. Four previously
sampled equivalences were rerun separately. The live adapter passed
19 tests, including 18 unmodified tests. All 18 public trace observations
matched. The gate observed 22 K entries and rejected 23 bypasses,
including the exact Rust visitor substitution.

The contract package passed 2,274 tests with K and 2,275 with
stock Rust. K failed 117 and ignored 4. Stock failed 116 and ignored
4. The runs shared 116 failing test names.
In the full pair, only the adapter failed `forma_rows_check::a_worst_case_write_is_checked_within_the_budget`.
The full check returned 1. Both dependent invocations exited 101.
The failing names, commands, compiler identity and counts are recorded
in evidence.json. Rung 3 remains blocked.

The sole difference in the full pair was the 10 ms Forma CPU budget
at contract/cli/tests/it/forma_rows_check.rs line 478. The adapter
run reported 11.914777 ms. I reran just that test with stock first,
then restored the adapter through the integration script. Both
isolated invocations exited 101. Stock took 11.466694 ms and the
adapter took 12.108316 ms. The integration control observed 22 K
entries. The isolated adapter test recorded zero completed calls
through those entries. Its timed body parses a design and checks
102 in-memory rows. The timing failure reproduces on stock and
remains in the recorded full comparison.
