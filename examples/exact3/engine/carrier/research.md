# Carrier findings

## Current audit

See the [response](AUDIT-RESPONSE.md) for the regression cases, the
[ledger](coverage.csv) for ownership and [evidence](evidence.json) for
the current results. The full check tests each directed fault with
the native suite and development Wasm. It records a binding only after
a successful native return and reruns the relevant executable with that
binding disabled. No integration claim extends to unobserved paths.

The two joins use base snapshot 007 (the carrier also vendors
base/toml/diagnostic.lsrk, which no snapshot publishes yet). They preserve the vendored bytes
and convert two-space levels to tabs while joining. Native record imports
alone cannot replace these joins because the code uses private helpers
and records whose fields are views or nested records.

The style API parser follows the input tape for ignored containers.
The TOML reader supplies sorted sibling links. The host retries only
after a private short-output result and preserves the workspace root.
The patch writer handles every TOML value shape (second pass), and
the refusal text of a patch manifest is toml's own parse error or
Cargo's lossy non-UTF-8 path text (third pass). Rust executes the CAS loop, channel, spawning,
unwinding, callbacks and app session. The drawing indexes use a dense
reverse mapping for swap removal and a separately built name table.
The local value reader keeps bad inputs distinct from short loans.
The data seam entry seam_lib_untyped maps both to SEAM_NONE. Internal
arenas now work in Wasm, so that previous limitation has been removed.

## Second audit pass (2026-12-15)

[observed] The patch writer was the largest miss. Neither audit found it.
The writer this session started from (f18bbc720) fails 24 of the 32
patch vectors now recorded from Rust `patches()`, on all three arms.
Keys were written raw, every string went into basic quotes, paths were
concatenated, and nested shapes were refused as an invalid manifest.
The vectors and the million-input generator only used plain names and
paths, so nothing compared the toml_writer choices. The current K follows
toml 1.2.3's document serializer, toml_writer 1.2.0 and toml_datetime's
Display, read from the pinned registry sources. It agrees on the 32
vectors and on 1,000,000 written random patch documents. Two of its
rules were found only by Rust output: `-nan` serializes as `nan`, and
`07:32:00.5+05:30` is a parse error while `23:59:60` is accepted.

[observed] kmutate found more than the audits sampled: 49 survivors
across nine carrier files in the first sweep. Most were untested
boundaries of loans (meta, words, stack, hash state), the full cargo
argument sequence, I/O error texts, and branches only the generated
stream reached. kmutate's command replays only the committed vectors.
Each survivor now has a vector or test, or an equivalence line.

[observed] Authoring friction under 335a4d45. A slice variable cannot
be rebound (LSR1013), methods cannot be called on a byte literal
(LSR0107), and `*=` is not an assignment operator. Each needed a small
rewrite; see BLOCKERS.md. Without recursion, the TOML writer walks the
tree through parent and sibling links and rebuilds dotted headers by
walking upward, which costs O(depth^2) per header. That is fine for
manifests, but it is a cost Rust's recursive serializer does not pay.

[observed] Host. On macOS 27.0.1 the Homebrew LLVM 21 ASan runtime
deadlocks at startup, and since 335a4d45 links with -fuse-ld=lld,
Homebrew lld 21 cannot read the SDK's TBD stubs. The lane ran with
Apple clang and an `ld64.lld` link to the Xcode toolchain's ld.

[inferred] Update 6 (shared records and borrowed arenas) does not by
itself move the named remainders into K. Those are the worker thread,
the channel, the CAS loop, catch_unwind, child processes, Cargo staging
and serde's non-Called Reply variants. They are OS or foreign-crate work.
[inferred] It could move the recorder vector and surface tables into a
K arena. That is the next step for drawing.rs.

[observed] Timing under 335a4d45 ([oracle/timing-335a4d45.txt](oracle/timing-335a4d45.txt)).
There were nine alternating pairs of 50,000 empty-list Adapter echoes.
Medians were 2.57 ms for Rust and 3.56 ms for K. The paired K/Rust
ratio had a median of 1.34, with a range of 1.19 to 1.74. Combined
peak RSS was 2,228,224 bytes. The host was shared, with a load
average of 28 to 68. K is slower in every pair, so Rust stays in
place. The bench does not exercise the patch writer.

Weak evidence: Linux x86-64 is untested. The timing has no quiet-host
control. The patch writer's datetime and float rules are
compared only on the shapes the vectors and generator draw.

## Third audit pass (2026-12-15, compiler 3214567e)

[observed] Moving to the snapshot 007 TOML reader was not a byte swap.
Events grew from 13 to 16 words, with AVL index words in 13 to 15.
Containers keep a child count in word 8 and an index root in word 9, and
`base_toml_get` returns 0 for a parent that is not a table. ec_cargo and
ec_patch_rows were rewritten against that layout. The reader also
reports short event storage separately (-4294967297), so the adapter
now grows events on STYLE_BAD-6 instead of failing.

[observed] The refusal text was the remaining declared difference.
base/toml/diagnostic.lsrk renders toml's Display, so ec_cargo_error now
writes the exact parse-error text Rust's `patches()` returns. 13 new
vectors were recorded from Rust and the K text equals each one. A path
that is not UTF-8 after Path::join gets Cargo's lossy message.
ec_lossy ports String::from_utf8_lossy (one U+FFFD per maximal invalid
prefix, and one for an incomplete tail), with 14 vectors from Rust. A
million edited manifests (1 to 3 random edits of a valid one) compare
`patches()` and `manifest_path_deps` texts with K.

[observed] The per-site probe (audit F2) found six adapter sites whose K
answer no run depended on: ec_config (a config read error), ec_stream
(a write failure), ec_queue at both ends and ec_post's credit return (a
full queue and a dead worker), and ec_surface (the roster a worker
prints, which only its parent judges). oracle/edges.rs reaches each
through the public API. It passes against the original Rust crate, and
each zeroed site fails it.

[observed] Merging port/exact3 at 9103dc16 brought a fix to the shared
style_api JSON reader that changes answers: `\u+041` is refused, as
serde_json refuses it. The carrier's copy predated it. Three new reply
vectors fail on the old copy and pass on the refreshed one. Neither the
audit's 3.5M wire lines nor the lane's generator drew a `\u+` escape.
The generator now does.

[observed] kmutate under 3214567e on the two edited implementation
files (cargo and manifest): 120 seeded, 113 refused, 7 survived. Five
survivors got a test or vector and two are equivalent. Inputs are pinned
by hash in oracle/km/second-audit/sweep5/inputs.sha256.

[observed] F4: vendor/num/text.lsrk now writes its two f32 thresholds by
bits. It is the one vendored copy that differs from its source, and
vendor-sources.tsv records both hashes and the reason.

[observed] Timing under 3214567e ([oracle/timing-3214567e.txt](oracle/timing-3214567e.txt)):
nine alternating pairs of 50,000 empty-list Adapter echoes. Medians were
2.54 ms for Rust and 3.41 ms for K. The paired ratio had a median of
1.36, with a range of 1.07 to 1.48, and peak RSS was 2,228,224 bytes.
Load averages ran from 92 to 167. K was slower in every pair, so Rust
stays in place.

## Earlier experiments

The remaining sections are the historical measurements and failures
through compiler 2f0700f0. Their pins, pass counts, dependency choices,
coverage and compiler limitations describe those runs only.

### What ran

The [replay](evidence.json) uses 56 Rust-generated cases and 45 K tests.
It compares ask and answer bytes, failure categories, plan listings,
source selection and framed SHA. Private tests cover the queue, recorder
slots, stop and retry, manifest projection, sorted and FIFO path order,
symlink cycles, process termination and Cargo output selection. All
101 ran on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved
2,422 sites and left 1,107 residual sites per target. Residual checks
remain in the build.

Integration links generated bindings in a private copy. The original
build.rs tests and build_tests.rs stay intact. The regular run includes
13 unit tests, one built test, five process tests and ten Caltrain tests.
One of the 13 exercises only the platform input implementation. The two
ignored builds run explicitly in a second pass. They build a Caltrain
worker, exercise real calls and check cache reuse. The drawing
configuration runs three more tests including current color and
direction and a panicking executor. Child death, broken framing, same
and different digest races and a full pipe are exercised by live tests.
The static vectors cover a subset of the live cases. They cannot
establish timing equivalence, arbitrary thread interleavings or cleanup
under every OS fault. No Windows host was exercised.

### Ownership and dependencies

K validates the value tape before requesting a data call and formats
listings including decode failures. It owns call wire encoding, parsing
and failure selection. The adapter projects the opaque app's query into
a completion, catches unwinds, materializes typed values and dispatches
I/O. The serde facade still handles foreign Reply variants and malformed
input diagnostics. Byte-equivalence for all serde spellings, escaped
member names and duplicate fields remains unproved.

Path interning keeps a FIFO for graph discovery and a distinct sorted
order for hashing. K chooses cycle and hidden-entry handling, SHA frames,
config error policy, cache rechecks, staging and publication. The walk
continuation holds depth and canonical-release flags. Rust stores
opaque path handles and executes one directory, metadata, symlink,
read or release request at a time. The K byte stream for a crate,
directory and file is checked against an independently calculated
SHA-256. Failure of an I/O request discards the unpublished walk.
The host still orchestrates parts of the digest, collects environment
values, stages files and launches Cargo.

The shared K TOML reader now validates documents and decodes names
and dependency paths. An initial probe showed a dropped dotted
crates.io patch when only an explicit section was recognized. The
writer now builds assignments from decoded events before resolving
relative paths. Dotted, inline, multiline and individual dependency
tables are covered. Arbitrarily nested patch values, byte-identical
toml::to_string output, detailed parser errors and non-UTF-8 platform
paths still need work.

The worker asks K to reserve credit before sending and to decide
between settling a full draw and retaining a retirement for retry.
K handles failed compare and send completions, owns the surface and recorder indexes, chooses which opaque handle
to swap out, and uses the logic ABI lane's draw encoder and reply
decoder. Session::draw and its live drawing contexts remain in the app.
Rust holds typed generic capabilities, channel buffers, synchronization
objects and callbacks. Platform-specific input.rs is left untouched.

Base snapshot 002 supplies the text, number, JSON, SHA and hex helpers.
The exact num, style API tape, kernel style words and logic ABI files
are vendored unchanged. The numeric files are from 4c2a6677. The
later records file adds only the unused NumSegment record. The local
merge at a4758abd supplied the ABI codec.
The plan/values bridge, session owner and formatting code need a native
Arena. value.lsrk is the local portable reader and renderer. The data
seam port at 57ddbe47c now calls plan_untyped_json via seam_lib_untyped.
Its slots, cells and destination use Arena. The portable replay still
needs the bounded reader because the Wasm target lacks LaserArena.
The helper also merges invalid input and a short output into SEAM_NONE. The shared TOML reader and position code are vendored unchanged from
base/toml. cargo.lsrk consumes events and manifest.lsrk writes patches. Native
integer record imports cannot move callback payloads or borrowed views
and do not remove the joined build for both targets.

### Compiler and mutation audit

The initial 378c10b8 join had 529 unique declarations and eight literal
eq_at needles. There are no Slice[i64] or arena_new calls. f32
thresholds in the numeric vendor code use typed locals. Scaling uses
f64 conversions. The largest fixed local is 800 bytes and Wasm
replays use a 1 MiB stack.

Run kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py' with
TMPDIR set to scratch. Every copy joins the K files, tests and committed
vectors inside the copy. The [reports](oracle/km) include nine files
and two different revisions of drawing.lsrk. Each run seeded 40 edits
except answer.lsrk which had 33 possible. Of 393 trials, 324 were
initially refused and 69 survived. No timeout occurred. Five edits
are [equivalent](mutation-survivors.tsv). The others led to tests
including worker liveness, full buffers, wrong JSON tags, Cargo
scope filtering and short directory stacks. Discovery-time line
numbers may precede edits. These counts describe the discovery runs.
All 115 directed mutations of the final join failed at least one of the
101 tests. The full runner rejects compiler failures as evidence of a kill.

### Failures and baseline

The first link failed with "ld64.lld: error: undefined symbol: printf".
The driver removes the forced linker only for Laser commands. A graph
integration run with a target directory shared across two workspaces
failed with "error[E0463]: can't find crate for exact_core_engine" and
"error: doctest failed, to rerun pass -p caltrain --doc". Isolating the
carrier Cargo output fixed the rerun, including doctests. A binding
named out failed Beam lowering. Explicit edit arguments and a local
named expected resolved the graph test compilation issues.

The [nine alternating pairs](oracle/timing.txt) cover 50,000
empty-list Adapter echoes. Median elapsed time was 2.59 ms for Rust and
3.41 ms for the linked K adapter. Checksums matched. Combined peak RSS
was 2,211,840 bytes in macOS time -l. Both implementations ran
in one process, so the measurement cannot separate per-arm memory.


### Independent rerun preparation

The audited checkout uses the unchanged base/narrow.lsrk from the
merge at 0aeed45e1. base_extent checks the wide count and the capacity
after multiplication and addition. The replay exercises zero, u32::MAX
and the first unrepresentable values without allocating gigabytes.
The Rust listing vectors cover depth 64 and 65, the count limit,
signed zeros, nonfinite numbers, invalid UTF-8 before trailing data,
empty strings and a one-field record. K tests separate the 64 MiB count
limit from remaining input length. They cover saturating pixel rounding,
missing piped stdout and the precedence of missing surface, invalid
arguments and arity even with a name count above u32.

The pinned baseline ran 75 tests on each arm. An archive at 5801c643d
passed 89 per arm, 102 directed edits and all 34 Rust tests, with
38 distinct successful native entry points including the two ABI
codecs. ec_frame calls ec_alpha and ec_pixel, ec_walk calls ec_entry
and ec_follow, and ec_cargo calls ec_manifest. The ec_stderr diagnostic
has K replay only.

A second [discovery pass](oracle/km/audit) used the nine implementation
files at 47f64fcd2 with `kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm'`.
Each copy joined its tests and committed vectors and ran development
Wasm with Lean and Node. Of 353 trials, 334 were refused, none timed out
and seven are [equivalent](mutation-survivors.tsv). Twelve led to
directed regressions for the integer writer, manifest precedence, root
and inline tables, absent fields, tuple width and stream progress. The
suite also mutates the negative integer threshold. A reserved test
binding named out initially failed to parse and became decoded_text.

A list of two minimum subnormals with opposite signs has 23 input
bytes and 656 JSON bytes. The old adapter reserved only 568. On a short
output the new adapter grows a checked loan and calls K again. The
regression compares the entire listing with Rust. The positive and
negative integer thresholds also have short-buffer probes because
the two formatting paths produce the same complete decimal string.

### Compiler refresh

The compiler moved from 378c10b8 to 2f0700f0 while the final directed
checks were running. The driver rejected the changed checkout before
publishing a mixed result. The remaining carrier run was stopped.
The rerun uses a single Wasm linker argument for the 1 MiB stack.
The earlier kmutate reports are from 378c10b8. Live checks on the new
compiler include the directed regressions, generated comparisons and
a negative control for each binding reached by the linked vectors.
The generated cases reuse grammar components and boundary values.
Counts measure comparisons, including repeated inputs.

Seed 0x649bce11 drives one million cases each for plan value listings,
calls, answers and manifest package names. Values cover all tag bytes,
nested frames, arbitrary floating bits, bad UTF-8, short fields and
control bytes. Envelopes vary key width, tuple and object forms,
whitespace and byte bounds. Cargo names include inline, dotted and
duplicate declarations. The comparison uses args_json, the original
serde types and the same toml::Table reader as Rust. Public refusal
text is compared for listings. Envelope and TOML refusals compare
acceptance because detailed parser errors remain Rust. The generated
answers use Called success and malformed cases. Other replies and
patch writing have separate fixed cases.

The final source archive at 060e89019 used 536 unique K declarations.
Both clean checks left all 172 files in the two crate directories
unchanged, including modification times. The linked vector example
refused 10 individual early returns. The comparison and integration
runs were on macOS arm64. Linux x86-64 remains untested.

The 2f0700f0 rerun for carrier measured medians of 2.34 ms in Rust and 3.22 ms with K. Combined peak RSS was 2,179,072 bytes. The [nine pairs](oracle/timing-audit.txt) had matching checksums. These are shared-host microbenchmarks.
