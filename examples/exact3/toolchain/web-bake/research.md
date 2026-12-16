# Web bake experiment

The Rust test in refusals.rs charges compilation on success and opens
on attempt. The initial experiment checks debug counters after clean
batches of several sizes, including no calls. The host lends three
words. K initializes and edits the bank. Private misuse cases check bank
width and index refusal. The integrated run checks charges again through the actual process
consumer, including attempts that trap.

The Rust reference uses no Cargo dependent for this executable.
The web publisher's app_data_publication_tests invokes it through
EXACT_WEB_BAKE. The relevant dependent cases are opt-in. Shipping code
stays in place and this lane requests no external reviews.

## Library

Base snapshot 006 supplies UTF-8 validation and JSON escaping. The K
writer uses the plan debug escape table and tracks the caller's free
space for each field. The vectors include empty and absent sources,
replacement, control characters, non-ASCII text and every smaller output
capacity. An insufficient buffer leaves an unpublished prefix.

[bench.csv](bench.csv) records alternating 100,000-call samples after
building K with release and Lean and the Rust monomorphized writer with
rustc -O. Dependency artifacts are from the debug test build (external
dependencies use opt-level 3). Both write 111 bytes into a 256-byte
buffer, excluding construction. Excluding the first pair, median times were 45.10 ms for K
and 3.92 ms for Rust. K validates each UTF-8 input again. No heap allocation
is required inside this K writer. The buffer measurement excludes process
RSS, stack and input space. This is a local cost observation, with no
shipping or integrated speed claim.

## Module and batch

The engine is K throughout; the adapter links no wasmi or wasmparser.
Module::compile runs wasmparser 0.228's reader and validator with the
feature set wasmi 2.0.5 enables, then wasmi's own module checks, in
the same order, so the first refusal and its text and offset are the
ones Rust prints. body.lsrk validates each function body and, in the
same pass, models wasmi's translator: which code is reachable, which
operands are constants, where blocks fold, the fuel each instruction
group costs and the frame size. exec.lsrk runs the result with wasmi's
traps, fuel (translation fuel charged before a lazy compile, execution
fuel per group), the 1,000,000-byte value stack (125,000 cells, a
callee frame starting at the caller's first argument) and the call
depth. The host lends five buffers: the program bytes, a u32 index
(wb_words), an engine table (wb_engine), instance state (wb_storage)
and memory (wb_capacity). The batch keeps the first request and reply
until K asks to replay or replace them.

What wasmi does that had to be found by probing, with the stock crate
linked beside K (oracle/wasm_inputs.rs):

* NaN results on x86-64. One NaN operand returns that operand quieted,
  sign kept. An invalid operation (and sqrt of a negative) returns the
  default NaN 0xffc00000 / 0xfff8000000000000. demote and promote keep
  the sign and shift the payload. With two NaN operands the winner
  depends on how wasmi's translator emitted the instruction (register
  or immediate operands, or a constant fold) and on how that handler
  was compiled: sub and div take the left; min and max the right except
  when folded; add and mul the right when folded or with a right
  immediate, otherwise the left. K encodes the form in the instruction
  (num.lsrk, wb_nan_pick). oracle/nan.lsrk holds the stock crate's
  answer for all twelve operators in all four forms. A first table,
  taken from a hand probe, had f32 add and mul wrong. The million
  generated modules never exposed it, because no generated module
  stored the result of two NaNs meeting in those forms; these vectors
  did. The generator now has a NaN probe and a NaN helper function
  (both operands as parameters, or one parameter and an immediate), and
  rejects the old table within 200,000 modules.
  The probe also found what K does not model: wasmi 2.0.5 keeps the
  latest value of each type in an accumulator register and sorts
  commutative operands register, slot, immediate, so a NaN coming from
  the previous instruction (a select, say) can win where a local would
  lose. Those cases compare by class (BLOCKERS.md). The whole rule is a
  property of the compiled wasmi binary on this host; another rustc or
  LLVM version could choose the other operand. R4 applies: off x86-64
  the generator does not expose NaN bits and the check skips
  oracle/nan.lsrk by name.
* Frame size: twice the local count plus the largest operand height
  over reachable code. More than 30,000 locals, or a frame over 65,535
  slots, fails translation. Translation fuel is charged first; after a
  failure every later call to the function gives the lazy-compilation
  error, not the original one.
* wasmparser reports "invalid result arity" for a typed select at the
  reader's buffer position, relative to the body in code and to the
  section contents in constant expressions. A five-byte s33 heap type
  is not sign-extended. "unknown binary version" pads with {:#10x}.

Evidence: 136 three-arm tests in the vm group: 75 module vectors from
the stock crate (the refusals.rs modules, fuel-boundary vectors where
the exact fuel at which a module stops is searched against wasmi, and
cases kmutate showed were missing: global.get in constant expressions,
br_on_cast flags 3 and 4, the atomic operators either side of those
that read a second index, an element type that is not the table's, a
five-byte i32.const), 48 NaN-selection vectors (oracle/nan.lsrk,
x86-64 only), 13 K tests of execution texts, traps, limits and the
lent reply buffer; six seeded faults; and the generator below.
names.lsrk, wasmparser's operator visit names and proposal groups, is
regenerated inside the check from the wasmparser source that wasmi
depends on and compared byte for byte. Its header had claimed this
before the check did it; a kmutate sweep exposed the gap, five of eight
table faults surviving. The generator's source is
split by topic (oracle/wasm_inputs.rs, wasm_inputs/generate.rs,
wasm_inputs/drive.rs) to stay under the 1,500-line cap.

The R11 generator builds type-directed random modules (control flow,
calls, call_indirect, memory, bulk memory, tables, references, every
numeric and conversion operator, traps, fuel exhaustion, large frames,
deep recursion) and byte-mutates a fifth of them. For each it compares
Module::compile against wb_compile, a full Batch (fresh evaluation,
retained replays, finish) against K driven the same way, and wasmi's
fuel after every evaluation against K's. One million seeded modules
run inside the check; the first difference fails it and prints the
module in hex. While it was being written it found: a folded float
operation that lost its operand form, a NaN payload rule for demote,
the f32 two-NaN rule above,
the reply buffer cap, the frame formula (operand height counted on
unreachable code), the 30,000-local and 65,535-slot limits and the lazy
failure state. evidence.json records the counts.

Residuals, none reached by a generated or fixed input:

* The element-segment fit error prints wasmi's store id, a counter of
  every Store the process has created. K cannot know it and writes
  `?`; the generator replaces the number by `?` on both sides and
  counts how often (BLOCKERS.md).
* wasmi rewrites branch offsets after translation and can then need
  extra constant slots, enlarging a frame. An offset beyond i32 cannot
  occur under the 16 MiB artifact limit, but the fallback constants for
  very large functions near the 65,535-slot limit are not modeled and
  not tested.
* Host costs: the index takes eight u32 words (32 bytes) per artifact
  byte plus 16 KiB, so a 16 MiB artifact lends 512 MiB; the engine
  table one byte per function; instance state a u64 word per global and
  table slot; memory up to the declared maximum (64 MiB at most) and a
  reply up to 16 MiB. wasmi itself allocates on demand. These are the
  largest costs of the port and are not optimized.

## Selection and publication

The reference compiler's private functions supplied by syn and quote
are exercised only in the Rust oracle. rust.lsrk stores byte ranges and
delimiter links. selection.lsrk finds the data declaration, projects
query arms and emits a token stream. This is a local subset of those
libraries. It handles the fixtures, plain paths, a direct dependency,
ordinary function signatures and string matches. It cannot reproduce
arbitrary Rust syntax, path generics, doc comments, all raw and escaped
literals or all whitespace, attribute and error rules. In particular a
balanced token stream can pass checks that a Rust parser would reject.

metadata.lsrk implements the needed JSON lookups with the base pull
parser. manifest.lsrk generates TOML and uses base SHA-256 and hex.
The Rust harness calls Cargo, resolves and canonicalizes paths, lends
the file lock, handles some selection and I/O errors, and owns the
platform command line. The installed toolchain mode is untested. The
projection uses zero-delimited UTF-8 names and assumes no interior zero.
Non-UTF-8 host paths remain a gap. json_error.lsrk formats syntax errors
using the offset from the shared pull reader.

main.lsrk schedules release and development modes, recognizes the
no-source case, and orders evaluation, final replay, trace, fold, hash
line, encoded plan and flush. The host handles opaque plans, source
sets, the callback to evaluate a tuple, clocks and the output stream.
The CLI oracle compares all plan bytes after the digest. It independently
checks the digest of each actual Wasm file. The guest includes a linked
K object and a foreign-call shim, so its artifact identity differs from
the original. Both guests run in Node for each publication mode with
five strings, including a 64 KiB argument that exercises memory growth.
Four small traces enter the three-arm suite. Output pointers are local
to each guest. The vectors retain the span length and the zero-sized
fixture object's alignment. The Rust guest still constructs the app,
allocates memory, invokes query and converts guest Value arguments and
replies. The host VM validates the entire request before calling it.

## Shared work and missing dependencies

All eight base files match snapshot 006. vendor/plan holds the unchanged
value implementation and its supporting reader, writer, pool, types,
entry and Unicode data. The check regenerates the Debug boundaries with
the selected rustc and compares the bytes. The frozen contract/cli and
web declarations are vendored as references. Joining K in a fixed order
is necessary for private record arguments, including machine and frame
state. The scratch join strips imports and normalizes indentation. No
Rust source or generated Rust table is needed to build the K product.

The local stand-ins in main.lsrk are the package and publication policy,
the web refusal wire shape in refusal.lsrk and the caller-side
publication operations. The production equivalents of
compile_path_mapped_with_omissions and RustBakeEntry new, evaluate and
fold have no callable K replacements at this checkout. The web data
group remains open. The integration adapter uses those actual Rust
dependencies, including Plan decode and encode. This preserves the
consumer's real behavior while leaving replacement work in those rows.
No runtime adapter uses the original web-bake module, wasmi, wasmparser,
quote, syn, serde_json or sha2 to implement a K operation.

## Strength of the checks

The Rust vector files cover 13 counter and limit cases, 15 refusal
renderings, 47 module and request cases, 12 CLI and guest traces and
21 malformed JSON diagnostics.
The unit cases for relocation, lock exclusion and publication selection
run verbatim at integration. Publication and filesystem effects cannot
be reproduced in Pilot. The larger executable tests include a real
Cargo cold build and warm reuse in both modes. The two original
integration files compile against the replacement and the four opt-in
web tests exercise its process interface. The other filtered web tests
are outside this measurement. Only lib.rs and the replayed test rows are
claimed at rung 3. The wider adapters hold enough host logic that the
other four rows remain partial at rung 2.

Eight seeded native comparisons run one million inputs each. They check
plan values and decode errors, Wasm memory declarations, app package
selection, Cargo library target selection, export declaration paths,
query projection and refusals, Refusal JSON or Debug, and the guest
header with complete or truncated calls. These are bounded grammars.
The guest generator does not validate arbitrary nested lists. The
memory generator does not validate arbitrary modules. The JSON test
compares syntax failure as a status. The smaller three-arm reader suite
compares exact errors, lines and columns. Four files also exercise the
CLI error protocol against the original executable. Generated comparisons are separate
from the smaller three-build tests. Some generators repeat boundary
values. The count measures trials, not distinct inputs.

The default run also requires 15 seeded K changes to fail a test and
compares a library probe with Rust before skipping each of 17 K calls.
A changed answer or failed process must result from each bypass.
These checks cover the facade. They do not test bypasses of every host
operation. The longer sweep samples individual implementation files.
types.lsrk only declares records. Its fields are exercised through the
VM and token tests. The sample is not exhaustive. Earlier misses
included a signed LEB, the final byte of a function, the first invalid
artifact size, a renamed dependency and an empty guest name. The extra
tests exercise all of these and check invalid state transitions before
a caller publishes a result.

## Findings during development

An import containing a zero byte exposed a truncated diagnostic. K now
stores its byte length at the end of the loan. A generated declaration
with a bad marker and mismatched constructor exposed refusal order.
wb_path now scans each path before comparison. This also reduced the
number of loops in wb_export_type to pass Lean. Counting certified
sites requires matching the named CheckIr and LEAN fields. A numeric
cache path can look like a fraction. Approved sites apply under the
compiler's entry assumptions. Residual sites still have runtime checks.
The gate does not establish semantic equivalence or termination.

## Regression probes

* A two-result function was refused as malformed by the earlier K VM.
  The present engine validates multi-value blocks and functions as
  wasmparser does; the generator emits them.
* A raw string query pattern was classified as a fallback. The selector
  now extracts the interior span and preserves its spelling in output.
  The seeded projection generator compares this with the pinned syn
  and quote implementation. Complex Rust expressions, raw identifiers
  and Rust-only escapes still need syntax work.
* Truncation after the colon of the rust key used to lose location
  information. The reader diagnostics now exercise every ordinary
  syntax-error category from the shared parser. File read failures
  during streaming and all malformed inputs have not been shown equal.

## Audit scope

[The mutation samples](oracle/sweeps) hold one kmutate run per file.
The library, CLI and guest files keep their earlier samples: 40 faults
in lib.lsrk, 8 per serialization file and 6 per publication and guest
file. The engine files were sampled under compiler 3214567e with the
`engine` group of oracle/mutate.py. That group compares names.lsrk with
the table the check regenerates, runs the R11 generator on 200,000
modules against a native build of the mutant, then replays the vm group
on all three arms. Eight faults per file were drawn, 96 in all (types.lsrk
declares only records and offers none). The recorded runs refused 85.
Of the 11 survivors:

* eight are the same program, each explained in mutation-survivors.tsv
  (exec 219, module 211 and 640, decode 227, admit 122, reader 123 and
  159, wmsg 217);
* three now meet new tests (decode 203: the atomic boundary vectors;
  wmsg 412: the element-type vector; interpreter 120: the reply-buffer
  test). Each was seeded again by hand into a copy and refused.

Earlier rounds found more, all since met: the f64 two-NaN rule (num 64,
now oracle/nan.lsrk), global.get in constant expressions (module 421),
and five table entries in names.lsrk (the regeneration above; the
rerun refused 8 of 8). Two equivalent changes in num (197, 264) are
also explained in the survivors file. Each sample is small. A survivor
recorded as equivalent is a claim about the program, given with its
reason.

The check compares ordinary Debug output. Alternate pretty formatting,
custom Serde serializers, allocation failure and platform path behavior
outside the tested host have no differential evidence.

The test-only selection generator includes the original private Rust
projection in its oracle process. Cargo can produce multiple libraries
named syn and quote. The harness selects syn 2 with extra-traits, then
matches the quote dependency using the pinned Cargo fingerprint layout.
A future change to that layout may require a harness update.
