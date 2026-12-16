# Session text

The [crate interface](../README.md) names the public operations.
The session lends a clock, keyed measurement table, byte store and
glyph face cursor. K owns key formation and retirement. A miss returns
a measurement request. The session lends it to the platform after
releasing the table, then supplies the result to K. Reentrant calls
can therefore advance the clock before insertion. The VM owns strings
and environment handles. K chooses the next guard operation from each
completion. The caller releases all backing buffers at session teardown.

## Data layout

A measurement request lends concatenated UTF-8 bytes and a strut
followed by seven words per run. K checks each byte boundary, counts
UTF-16 code units, preserves every later style in the run payload and
selects the original style row that goes to the platform. A cache key
includes seven style and width words, the byte count, text and spans.
The fixed measurer counts Unicode scalars. It rounds wrapping via the
vendored libm integral.lsrk, which matches base 007. The adapter passes the
target architecture into K. For a tie of two zeros, x86 takes the
second operand. On arm64 the minimum takes the negative sign if
either operand has it, and the maximum only if both do. The optimized
Rust probe compares all eight min and max pairs on the current host.

The table allocates on first use. Four header words, 8,192 chain
heads and 4,096 eight-word entries cost 163,856 bytes. Keys live in
a separate caller-grown buffer. Identical hashes still require equal
lengths and bytes. A cold table clears on capacity. A recent hit
retains rows used during the last 1,024 requests and packs their keys
in insertion order. Rollover rebases row clocks and the last hit before
charging the new lookup. The original host tests can set the public
test clock one request before rollover.

Guard operations 1 through 11 cover string acquisition, exception
queries, release and reading metrics. Operations 12 through 14 guard
wake callbacks. Operations 15 through 19 attach or borrow an environment
and release only a transient attachment. The terminal determines the
result. A guard holds no VM pointer between requests.

For glyph tails the host lends face rows and the current face count,
revision changes, mounted node IDs with masks, and glyph removals. Each
wire is an opaque string from the scene. The encoder chooses updates,
removals and duplicates in input order and writes the outer EXGL tail.
The seen set uses caller storage linear in the row count. The shaper
and JNI bridge come from the unchanged [Android text port](vendor/android/README.md).
The hybrid requests plan decoding, stack registration, shaper attachment
or a layout factory, then opening. A missing local object ends the link.
When a bridge constructor declines a valid local reference, K requests
deletion before returning its diagnostic. The platform supplies object
handles, the engine and plan views, and the actual VM table calls.

A nested measurement uses a new AhParagraphCall. Both equal-key and
distinct-key synchronous reentry run on the reference and replacement.
K sizes the key store after the nested call has returned. An outer
publication to the same key replaces the nested one. For a native
build without inline text K selects only the first run. Full paragraph
mode sends all runs and passes the strut for multi-run text.

## Reproduction

Run `./text/check.sh` from the crate. The capture enables the Tier-2
feature and exact_tier2_text configuration together. A shadow table in
the observer compares every call in measure/tests.rs. The reference
clock, hit status, complete results and table size stay authoritative.
The three-arm replay takes twenty initial keys per test at most, plus
guard traces, fixed measurement boundaries, all recorded tail calls,
stack members, revision updates and the eight plan, object and bridge
outcomes. A second fixture boots real sessions through the Android-only
entry with mock JNI tables. Both the reference and replacement compare
all 577 calls and terminal errors in 28 cases with boot.jsonl. This
exercises the JNI table ABI on the host. It does not exercise ART. The Wasm replay uses a 512 KiB test
stack to hold the private fixtures. The release library uses the normal
stack and takes its storage by loan. `./text/check.sh audit` repeats
the mechanical edits. `./text/check.sh bench` times fixed measurement
in alternating pairs with a warmup. Its input includes a supplementary
scalar, a newline and width changes across the wrapping threshold.

The text check runs the provider's portable program and builds TaSession
and TaJni as separate owners. The default joined build omits the Cargo
Tier-2 feature. Use the group command above to exercise both owners.
For new measurement and boot sweeps, run kmutate with two jobs and a
limit of 40. Use the group mutant command for the fast stage and replay
for the full stage, with a private target directory in each copy. The
fast stage checks the Wasm trace and every exported private test.
The check verifies the [input hashes](oracle/sweep.json) for the two
new sweeps, including the compiler pin, joined K files, vendor files
and replay scripts. The other three files retain their earlier samples.

This group contains 432 implementation lines in K. The capture,
marshaling, generated-input and rounding checks use 824 Rust lines.
The replacement adapters use 454 Rust lines, replay uses 392 K lines,
and the driver adds 389 Python and 10 shell lines. These numbers
exclude vendored sources, generated bindings and the parent utilities.
