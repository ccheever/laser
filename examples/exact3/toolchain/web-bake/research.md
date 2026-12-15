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

The runtime uses no wasmi or wasmparser. The K decoder scans binary
sections, loads bounded memories and tables, indexes block ends, and
executes the guest with explicit stacks. The stack and frame arenas
expire on every return. The Rust adapter supplies zeroed backing
storage and keeps a copy of the first input and answer until K asks to
replay or replace them. The program index costs 16 bytes per artifact
byte plus 64 bytes. The backing buffers may reserve the declared maximum
memory and up to 16 MiB per reply. These are significant costs.
The decoder and exact-one check use the unchanged plan value owner.

The differential includes each forbidden feature and all four bodies
from refusals.rs. The native adapter also passed both corresponding tests
unchanged. The real 50,743-byte fixture ran twice through K, fresh then
retained, returning number 2 for countOtherLetters("bb"). The module
implementation is partial. It lacks the full wasmparser and wasmi
validation rules, extended reference and table forms, multi-value blocks,
several float instructions and exact invalid-module diagnostics.
An instruction budget with a direct self-loop exhaustion rule does
not reproduce wasmi's translated block costs. These differences matter
even when these particular tests agree. Do not run untrusted modules.

The first 40 refusal mutations left four survivors. Added invalid UTF-8
and exact-fit string tests. A zero length cannot be a successful
base_quote and reserving an extra byte before the two-byte escape still
leaves too little room for the closing quote in either case.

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

* A two-result function was refused as malformed. Signatures now
  record the count for internal numeric results and returns slide the
  full result window over saved locals. Both a standalone declaration
  and an executed call returning an i32 address and i64 value are in
  the module vectors. Block signatures with a type index, full operand
  validation and the original engine's limits remain open.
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

[The final mutation samples](oracle/sweeps) contain 154 refused
changes across 17 implementation files. They include 40 in lib.lsrk,
eight per runtime and serialization file, and six per publication and
guest file. Each file was sampled separately, with failed samples
repeated after adding missing tests. The two equivalent changes from
the earlier larger formatting sample remain in mutation-survivors.tsv.
The check compares ordinary Debug output. Alternate pretty formatting,
custom Serde serializers, allocation failure and platform path behavior
outside the tested host have no differential evidence.

The test-only selection generator includes the original private Rust
projection in its oracle process. Cargo can produce multiple libraries
named syn and quote. The harness selects syn 2 with extra-traits, then
matches the quote dependency using the pinned Cargo fingerprint layout.
A future change to that layout may require a harness update.
