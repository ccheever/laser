# Route specification study

The initial probe calls the original split_parts item in isolation on
patterns harvested from all three test sources plus edge and seeded cases.
The module is private. This does not yet show crate integration. The native
library and freestanding wasm32 each reported 74/122 approved sites with
dependencies. Six sites in the two route functions retain checks. The
three-arm run refused reversing leading slash recognition (76/147 passed).
The differential checks offsets as well as lengths, including empty tails.

The benchmark in baseline.txt includes output allocation on both sides.
The K path additionally validates incoming text and allocates a conservative
upper bound of two u32 words per possible part. Rust gets a valid str and
collects a Vec of borrowed strings. The combined benchmark and generated
comparison process peaked at 2326528 bytes RSS. This is not per-arm memory.
Scheduling noise is large and these observations establish no parity.
Base 006 provides UTF-8 validation. WebSpan imports directly from types.lsrk.

## Codec and locations

The pinned location store and URL routines are private and use spaces.
The joined build takes copies converted to tabs with no other changes.
Their original bytes are under vendor/location. A direct source join
failed with "mixed indentation. Use one tab or two spaces per level
throughout the file". The shared web sanitizer owns script escaping and
base snapshot 006 owns UTF-8, byte comparison and JSON quoting. The K
codec constructs the data and emits the browser source directly. Static
fragments from route-url-input.js, route-url-encode.js and the Rust
literals are committed in K. No Rust input is needed to build K.

The isolated oracle executes the original emit_codec, name, feature and
guard-expression methods using their production helpers and a stand-in
presentation enum. The 39 native comparisons include the test suite's
rich spec and variants that exercise contexts, typed parameters, pages,
spelling, sorted keys and redirects. There were zero differences.
This does not cover construction from plan, controller enforcement or
the tests that build an app. No end-to-end claim follows from it.

## Whole-plan probes

The current join can consume the unmodified location store and URL files
directly. The lead normalizes indentation in scratch. The plan code layout
is the unchanged plan/code/layout.lsrk. The K worklist uses immutable stack
links and duplicate-suppressing joins. A second traversal follows enclosing
frames, resource inputs and derive bodies to classify shared hrefs.
WebSpan is the only imported web record needed in these algorithms.

The first capture of the assigned suites and the additional bytecode
probe produced 151 calls and 106 distinct input/result pairs. All matched
natively. With the earlier codec sample, 145 passed on all three builds
and wasm32. The ten assigned tests passed with the three private modules
replaced. The library run reported four failures about missing bin/esbuild.
The first dependent run reported seven failures including two missing
target paths. The stock comparison and the mutation audit are pending.
