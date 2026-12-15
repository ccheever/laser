# Web bake experiment

The Rust test in refusals.rs charges compilation on success and opens
on attempt. The initial experiment checks debug counters after clean
batches of several sizes, including no calls. The host lends three
words. K initializes and edits the bank. Private misuse cases check bank
width and index refusal. The tests do not establish the scheduling of
those events until the interpreter is integrated.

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
buffer, excluding construction. After the first pair K took about 44 ms
and Rust 3.5 ms. K validates each UTF-8 input again. No heap allocation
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
validation rules, extended reference and table forms, multiple results,
several float instructions and exact invalid-module diagnostics.
An instruction budget with a direct self-loop exhaustion rule does
not reproduce wasmi's translated block costs. These differences matter
even when these particular tests agree. Do not run untrusted modules.

The first 40 refusal mutations left four survivors. Added invalid UTF-8
and exact-fit string tests. A zero length cannot be a successful
base_quote and reserving an extra byte before the two-byte escape still
leaves too little room for the closing quote in either case.
