# Filesystem experiment

[observed] The first slice checked the ASCII put guard on the 12
case variants, the permitted blob path and 99 additional inputs. The
112 decisions matched the pinned executable. The K test passed all
three arms and Lean approved 7 of 11 sites, leaving 4 checked. Rust
still owned actual writes in this comparison. See oracle/slice.sh.

[inferred] Match end-to-end CLI reads with both binaries on Linux.
Time paired warm resident get batches including transport, alternate
order and compare every response. Report median ratio, range, an
identical-binary noise control and peak process RSS. Keep startup and
transport visible. No adoption claim on this baseline.

[observed] The local codec uses the SHA round constants from Laser
std/sha256.lsr. Base64, SHA compression, padding, UTF-8, unsigned
conversion and the JSON parser are K. A contiguous byte loan with
length-prefixed spans permits embedded zero bytes. JSON retains linked
sorted object slots and replaces duplicate keys. An Arena[u8] probe
failed with "[LSR0107] unknown Arena method `as_slice`". The node
arena needs no byte view. Three tests passed. First verification said
"Lean cutpoint check failed. Function not proved." for fs_decode,
fs_sha and the codec test. Binding division and cast results before
the loops cleared all three (253/478 sites approved). These checks
do not establish codec correctness. The CLI comparison will cover
larger buffers.

[observed] Directory traversal and enumeration passed five tests
including bounded selection and filtering. Lean approved 346/660
sites. Linux directory records are parsed in K. The host still needs
to supply descriptor effects. Replay keeps prior read bytes in a
monotone byte loan. Shortening a reservation after a short read is
safe only for its unused suffix.

[observed] After merging the revised lane rules the scratch overlay
includes the original tests.rs verbatim in a test module that records
operate and read_request calls around the unmodified stock functions.
The Rust library and main.rs are unchanged during harvest. The first
harvest passed 1 library and 18 binary tests including seeded cases.
The racing test records calls without snapshots because a pathname
snapshot cannot track a held descriptor through atomic exchanges.
Direct library-only cases also require live adapter tests.

[observed] 121 pre-retention responses and resulting disk images matched.
The first vector test failed "FAIL test_fs_vector_0: pilot=Ok(0)
arm1=`test_fs_vector_0 0 0` arm2=`test_fs_vector_0 0 0`". A diagnostic
returned 100001 (grow request). Reserving the actual completed read
length and sizing the harness for the largest body gave 126/126 across
the three arms. The harness stores OS-provided byte ranges and completion
rows, never the derived K workspace. Rust produces the expected replies.

[observed] All 158 captured stock images and replies including
retention matched natively. The replay suite passed 163/163 across
all three arms, with 749/1153 sites certified in the joined library.
Cache totals reuse only the immediately prior valid 68-byte completion.
Payload creation occurs after admission and prior to the envelope.
Failed writes can leave linked payloads. Captured snapshots check these
partial effects and the live lock record.

[observed] The first integration run failed at the bounded test's root
open with "Os { code: 9, kind: Uncategorized, message: \"Bad file
descriptor\" }". Assigning the return slot on suspension overwrote
the pending call's fd. Publish fd and offsets only on ordinary success.
All 18 live filesystem tests and all 110 contract library tests then
passed. Rust owns the API conversion (including the lifetime of Files
returned to clients), syscall and callback execution. The caller lends
the session and buffer to K. Replaying a callback consumes its receipt,
so a FnOnce runs exactly once.

[observed] The revised lane contract replaces the earlier timing plan
with one smoke workload. Run check.sh bench once, alternating order
across three pairs of 256 resident gets of the same 4096-byte file.
Include process launch and pipes, use wall-clock nanoseconds and peak
KiB from GNU time, and check every response byte. No timing gate,
noise study or claim of adoption parity.

[observed] The initial 24 mutations rejected 22. Inverting release kept
the same removal count for two candidates, while changing which file
survived. Changing the missing-head refusal escaped the stale-present
case. Add a single referenced candidate and an absent head with a
non-null previous digest to the Rust harvest. Keep the two-candidate
case, the stale-present case and disk image comparisons. The live
snapshot suite also checks both stable sides of the symlink exchange.
The original race runs independently.

[observed] Sharing one Cargo target between the overlay and reference
reused a harvested test binary in the stock run ("NotPresent", 16
failed). A separate target-dir under scratch/target/reference fixes
that collision. The overlay holds a copy of the workspace. Its lib.rs
is replaced only for integration. The stock comparator restores all
source files before running the dependent.

[observed] Compiler dc92ac9b shares public records with flat integer
fields. A boolean in FsKind and a record argument in a two-module
probe both failed (see lane BLOCKERS.md). No repeated declarations
could be removed. The fixed join still serves nested records and edit
parameters. The base directory had no numbered snapshot at this merge.
Local helpers include fs_utf8, fs_cmp, fs_decimal, fs_uint, fs_sorted,
the Base64 and SHA-256 code and the JSON object arena. There are no
other Exact3 crate dependencies to vendor.

## Results on Linux x86-64

[observed] The joined native64 build on dc92ac9b passed Lean with
786 of 1,198 sites approved and 412 residual checks. The 173
non-racing JSON snapshots, including both stable sides of a swap,
matched the live K executable for reply bytes and postimages. Replaying
the completions gave 178/178 under laser test including five earlier
K tests. All 25 seeded mutants failed their named tests. The standalone
spelling check still matches 112 stock decisions. The adapter passed
the 18 unmodified tests and a separate direct API trace with 18
observations. The latter compares held parent behavior, cancellation
and retry, visibility during the callback, bounded refusals, name order,
link identity, rename, lock contention and visitor progress.

[observed] One check.sh bench run used the default release Cargo
profiles and clang -O3 -ffp-contract=off. Numbers include the Linux
request driver. Peak RSS is for the process, without per-object
allocation counts.

| Pair | First | Rust ns | K ns | Rust KiB | K KiB |
|---|---|---:|---:|---:|---:|
| 1 | Rust | 12159868 | 23585404 | 1536 | 1536 |
| 2 | K | 11283533 | 23765324 | 1536 | 1536 |
| 3 | Rust | 11308051 | 22907547 | 2304 | 1536 |

[observed] K was slower on all three pairs. This run does not support
replacement. The repeat-until-next-effect implementation reparses a
request after each host completion and retains all borrowed read bytes
through the request. Inventory uses 64 KiB reads but buffers complete
files for hashing. A byte loan has u32 offsets, so large requests can
fail even where a streaming Rust inventory succeeds. A caller-owned
Vec supplies physical storage and the receipt log. K owns span layout,
the allocation cursor, result object, names, traversal stack and
publication plan. The kernel owns locks and descriptors. The host
executes close requests and releases storage on teardown.

[inferred] This design favors a small auditable host boundary over
bounded replay time. Repeated work can become quadratic with the number
of effects. A continuing K owner with explicit checkpoints could reduce
it. This trial separates neither allocator cost nor repeat computation
from I/O. There is no evidence for Wasm or Windows execution, general
JSON equivalence, large-tree streaming, arbitrary allocation failure,
or survival of a native trap. The tests supply trusted receipt streams,
and Lean does not validate the system call ABI.

[observed] Additional first-line probes found that a request missing
its root returned JSON with exit 0. Stock returned exit 1 and
`Error: Custom { kind: Other, error: "missing root" }` on stderr.
The missing path and token in an initial lock request had the same
distinction. The K step now returns a fatal message for those fields
after cleanup, while the read server retains its per-line responses.
All five live probes matched the stock exit and streams. This change
followed the one baseline run and does not change the read workload.

## Evidence boundary

[observed] On the final CLI path, Lean approved 788 of 1,201 sites,
leaving 413 runtime checks. 178 live vectors (173 captured snapshots
and five fatal argument cases) and 183 three-arm tests passed. The
first fully paired contract run passed 2,275 tests, failed 116 and
ignored four on each backend. The two failure name sets matched. An
earlier standalone stock run also failed
`forma_serve::check::tests::the_newest_job_is_built_and_a_failure_under_the_key_stands`
with "broken again: the newest build fails". See evidence.json for the
latest comparison. The port stops at rung 2. Passing the library tests
alone would miss these dependent failures.

[inferred] Existing failures prevent a clean integration claim even
when the same names fail with stock. The differential evidence covers
the Linux operations and traces exercised here. It cannot certify
the behavior of all possible interleavings. The per-effect history is
trusted and comparison of a reply alone can miss a wrong target, as
the first release mutation showed. Comparing postimages and testing
an unambiguous single candidate address that particular gap.

The final suite rejected all 26 mutants including the fatal-field
change. The original 18 filesystem tests and public API trace passed
again after that change. Line totals in coverage.csv follow BRIEF.md
and count the final empty segment in each newline-terminated file.

[observed] The final contract run passed 2,274 tests with K and 2,275 with
stock. Four tests were ignored in each. All 116 stock failures also
failed with K. The additional K failure was
`forma_serve::check::tests::the_newest_job_is_built_and_a_failure_under_the_key_stands`.
It passed in the first paired run and failed in an earlier stock run
(scratch/stock-dep.log). The cause remains unresolved.
