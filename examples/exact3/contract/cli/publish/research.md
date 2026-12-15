# Publication study

## Surface selection

The oracle runs the pinned private reader on actual files in a scratch copy,
with both orders harvested from its unit test. K compares OS path components,
including a separator against a hyphen, since a bytewise path comparison
would reverse those two. A missing incumbent means a strict timestamp
threshold. Once a candidate exists a tie selects the smaller path.
The optimized comparator benchmark excludes filesystem enumeration and
uses borrowed inputs without heap allocation. Peak RSS covers the entire
paired process. It cannot isolate either implementation.

The first 77 comparisons agreed on optimized native, forced sanitizer
and Pilot. Reversing timestamp order failed 27 of them. The initial
link failed with `ld64.lld: error: could not load TAPI file ... unknown target
arm64e.x1-macos`. Dropping Clang's override to LLD on Darwin selected the
installed system linker and passed. [Paired samples](baseline.json)
measure only the selector under this machine's varying load.

## Surface maps

Base 006 supplies UTF-8, serde-compatible event reading, key sorting,
number rendering, JSON quoting and SHA-256. The group stages these
unchanged modules in dependency order. The join only normalizes leading
indentation and strips imports. Arguments use Value semantics and keys use
a typed visitor before normalization. A malformed value hidden by a
duplicate name must still invalidate the warning map. The host lends file
bytes, executes directory requests, materializes returned maps and
resolves plan-analysis callbacks. The shape selector consumes those
callbacks, so this remains partial. The oracle now includes 21 documents
per reader and compares the parser's diagnostic on syntax failures.

## Transaction effects

K issues one request at a time. A failure creating an external slot
marker requests removal of only the empty directory before recovery.
A failed commit requests rollback. A failed cleanup after commit still
reports success. The private tests inspect the request sequence, stale
completions, cancellation and restore identities. The Rust oracle also
checks real owner files, the marker-before-pending failure, journal bytes,
slot spellings and stage ownership. The adapter uses real file and
directory handles. Its reference fragments are listed in
[install.py](oracle/adapter/install.py). The Rust journal reader,
canonicalization, lock set, recovery walk and diagnostic formatting
prevent a complete row. The integration copy leaves the original tests
intact. All 16 focused observations passed in the first adapted run.

## Manifest reach and fixtures

The oracle reuses the private faces and catalog bodies, an existing
tool-bearing app and generated JSON values. K validates price types,
unique item IDs, allowed doors, destructive consequences, description,
name length, parameter declarations and return shape. It uses a bounded
open-addressed index for catalog IDs. The corresponding adapter still
converts borrowed manifest and signature values, calls the agent and auth
passes, mutates the plan and renders diagnostics. In particular the
negative face replay compares refusal class, not final diagnostic text.

The 22 launch calls and 8 GUI, terminal and CLI invocations are captured
separately in [compiler_inputs.jsonl](oracle/compiler_inputs.jsonl).
These are observations of the Rust compiler. They do not certify K
lowering, encoding, generators or command handling. Driver, analysis and
command have only inventories in this checkout. The two test rows stay
at zero. The mutation audit and full stock/adapted suite are independent
of the 3-arm replay. Neither a stock failure nor matching failure lists
give integration credit.

## Directory requests and fault controls

The first adapter owned read_dir recursion. The K scan now owns traversal
decisions and the depth of the iterator stack. A missing declaration or
root directory ends the scan. A failed child open resumes its parent.
A missing entry, failed metadata lookup or unrelated file leaves the
incumbent unchanged. The host retains the selected path on request.
Cancellation drains every live iterator. The selector still sees each
candidate's original OS bytes. Traces cover mismatched session, generation
and sequence, short loans, repeated completion and exhaustion.

Both generated streams use a fixed 32-bit generator. For each of a
million iterations the first stream compares the two map readers,
slot-name admissibility and timestamp selection with Rust predicates.
It covers truncation, duplicate declarations, depth boundaries and
165,668 instances of invalid UTF-8. It observed 335,047 valid declarations
and 664,953 refusals. It compares projection or refusal, leaving exact
parser messages to the fixed vectors.

The second stream uses the pin's private catalog and face decisions on
generated values, without the filesystem and Plan methods around them.
It also checks substitutions against Value updates, journal bytes against
Rust quoting in field order, and stage names against a generated allowed
set. In one million calls per operation, 636,518 catalogs and 770,744
tool faces were refused, 301,322 substitutions were skipped, 90,910
journal paths were invalid UTF-8 and 645,960 names were outside the
allowed set. All nine million results matched. The complete manifest,
recovery and filesystem protocols do not have million-case generators.

The scratch control inserts a default return before each generated Rust
forwarder in turn. Each of the 23 early returns broke the live probe.
That result covers the bindings. It cannot establish that every Rust
caller crosses its intended boundary. The publication and manifest
adapters still do material work. The negative timestamp control also
checks for a named replay failure, so a failed build is insufficient.

## Dependencies and friction

The K-only build reads no Rust source. The local helpers in json_view
supply compact token offsets, field selection and error formatting.
They depend on the unchanged base 006 JSON, text, numeric and digest
modules. The scan uses fixed-width biased seconds and raw Unix bytes.
The host still supplies SystemTime, OS directory entries, descriptor
operations, lock ordering and process-specific entropy. The current
full Plan callbacks use exact_plan_analysis surface_record and
canvas_performance with Rust Plan rows. The separate face join borrows
the lead's compatible agent modules and their row transport.

In the scan fixture, byte views cannot be rebound. A named literal plus
a variable prefix length can express the desired shorter view. Calling
take on the literal directly produced LSR0107. Joining base's digest
and other sources required normalizing leading spaces to tabs on staging.
The unchanged files remain available for the base snapshot check.

## Differential results

The final replay ran 258 Rust observations and 18 protocol tests. Native
optimized, sanitizer, Pilot and Node Wasm each passed all 276. Native
Lean approved 1,033 of 1,556 CheckIr sites, leaving 523 checked at run
time. The Wasm build includes the replay exports and approved 1,757 of
2,305 sites with 548 residual. Neither result establishes termination or
proves the adapter's filesystem behavior.

The reverse-time control failed 28 tests. The randomized mutation audit
seeded 40 changes per file. All 40 were refused in surface and scan, 39
in publication and json_view and 38 in reach. The four survivors are
[documented individually](mutation-survivors.tsv). These are sampled
faults. The initial audit found that a stale sequence masked the short
reply and that a short output did not distinguish two quote errors.
The corrected scan and publication runs refused both faults. No timeouts
occurred in the final samples.

## Timing and memory

On macOS arm64, over nine paired samples of one million newest-source
comparisons, Rust's median was 41.010 ms and K's was 9.158 ms. Each
selected 261,905 paths per sample. The two implementations shared one
process with a peak resident size of 2,097,152 bytes. The run includes
the K ABI call and Rust's Path operations. It excludes directory I/O,
compilation and publication. These figures measure a small selector on
a busy machine. The [raw samples](baseline.json) allow a fresh comparison.

## Integration attempts

The first Cargo run stopped partway through the 1,928-case integration
binary. The harness now obtains its test list and runs unreported names
in groups with one test thread. It retains the first failing Cargo exit
and identifies the aborting case on retry. This is the same test binary,
with no stack-size change or test edits. An initial parser assumed names
were followed immediately by the result delimiter. Rust marks expected
panics with an extra annotation. The corrected parser includes those
tests and retains the failed expected-panic assertion in theme.

Both stock and publish-only Cargo runs exited 101. The following targets
failed. These excerpts are from the scratch logs.

```text
error: 6 targets failed:
    `-p contract --test compile_cost`
    `-p contract --test it`
    `-p contract --test llp1248_wave1`
    `-p contract --test pages`
    `-p contract --test ported`
    `-p contract --test vnext`

stock    apps/notes/app.contract: 34025139 instructions exceed 33762858
adapted  apps/notes/app.contract: 33856008 instructions exceed 33762858
fatal runtime error: stack overflow, aborting
```

The shop module failed with syntax-expected-declaration. The plain-plan
wire image compared 5e1cbc29… with 394a5da3…. Ported-entry comparisons
differed on plan bytes and omission records, and vnext reported a style
alternative missing for style.transition. See the failure lists and
resume attempts in [evidence.json](evidence.json). The repository gate
passed, including 22 budget regression cases and 1,980 LLP references.

The final stock and publish-only runs each reported 2,275 Contract
passes, 116 failures, two ignored tests and one abort. All 1,928 names
in the integration binary were attempted once across each original
report and its previously unreported cases. The same 116 names failed
and stack_depth::deep_whens_fit_a_small_stack aborted in both runs.
The dependent exact-agent-mcp passed 19 of 19 in each. All 16 focused
publish and recovery tests passed, including two private unit tests
and the four cases in the assigned integration files. Adding the agent
group's K face implementation yielded 19 of 19 focused passes.

These results were collected in stages after fixing the resume parser
and two mutation tests. Only the two full Cargo suites remain failed
in the recorded evidence. Both compiler-test files still need a real
K driver. The retained Rust host and callback work independently limits
the source rows to partial differential coverage.
