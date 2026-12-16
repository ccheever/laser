# Renderer values experiment

The oracle includes the pinned view source by path and the original pixel
viewport methods. It checks public still views against the linked crate,
and takes the nested receipt input from refusal_wire.rs. The private
harness catches pixel fit and perspective errors at the call boundary.
The full integration retains the actual panic and receipt paths. Its
first build failed with E0639 constructing a non-exhaustive Camera.
The adapter now fills a caller-provided camera value. This preserves
the host type without repeating projection or validation in the adapter.

The native and Wasm verification each approved 318 of 349 sites.
The 31 remaining guards still execute. All 21 tests passed with 1,271
vectors, including each of the 125 discriminants, every element of a
pose, both viewport axes and boundaries of the lens domain. Adding a
half-pixel tie across zero and fractional anchors caught two sign
mutations that integral translations hid. The code uses game/math
for explicit libm tangent and pose operations and game/data for the
wire format, with UTF-8 validation from base snapshot 005.

K places the affine matrix, viewport and pixel camera in a 104-byte
loan. Building uses a 156-byte request and a 60-byte mixed pose/lens
array. Projection adds 36 query bytes and a 24-byte output. No heap
allocation is needed there. The shipping Rust projection takes a Vec3
and borrows its view. On this arm64 host the generated ABI took 26.78%
longer for 200,000 projections (paired-median 95% bootstrap interval
+26.57 to +26.85%, 21 pairs after three warmups). This isolates the
public Rust path and one native call per point, with matching checksums.
It omits rebuilding the input view for each call. A batched comparison
and equivalent flat Rust control are still needed before adoption.
Keep shipping Rust. A panel could not run under the lane's restriction
on reviewers and remote calls. Astra 6.3, Fable and Neon remain open.

All 191 generated mutations were rejected on the final pass. The
[per-site results](oracle/kmutate.tsv) exclude the 18 explicit faults
in seeds.tsv. Use kmutate on each implementation file from the crate
root with `--root . --run 'python3 oracle/mutate.py values WORK'`,
substituting an absolute smoke work directory for WORK.

## Component declaration

The new list vector records the actual crate and module spelling, both
IDs, the index, class and five cardinalities. It caught no differences in
1,272 vectors, 22 tests on each arm and Wasm, with 19 explicit mutations
refused. The list is immutable. Native marshalling reserves 72 header
bytes and 96 name bytes once. K fills the caller's storage and omits
the names in delivery. The Rust trait needs constants at compile time
and a Listed witness. It binds the same literal IDs and index and
checks these against the runtime result before exposing static references.

## View and fault boundaries

A still view now publishes a shared header only on success. The specialized
projection modes select a result in K. The shared fault record uses one
as its first valid tag. The original mask ABI has zero as its first
discriminant. Both representations now run against all 125 Rust tags.
The expanded replay passed 23 tests with the same 1,272 Rust vectors.

## Catalog and sink

catalog.lsrk commits the 74 declaration rows. The build never reads Rust
to create K. Each row contains a code, an ordered signature and a sequence
of literal and argument references. Values 1 through 7 name the borrowed
or scalar argument. Bit 4 selects hexadecimal. The only floating case
uses base_display from base snapshot 007. Integers use base_digits except
for hexadecimal pose slots. The small hex writer is local. The shared
game-data copy supplies byte stores and the renderer already vendors
the game-math closure for tan, floor and pose interpolation.

The test generator uses Rust's signatures to call the private functions
by path. Its first 0.1 literal inferred f64 during conversion to Argument,
outside the function's f32 context. The corrected probe explicitly uses
f32. All 89 diagnostic vectors then passed with 1,272 other vectors on
the three arms and Wasm. The typed delivery probe checks codes and
argument order independently, including text with embedded NULs.

The receipt ABI sends up to nine inline bytes followed by a borrowed
payload when requested. This avoids copying arbitrarily large UTF-8
and format arrays, retains the callback for empty bytes and preserves
the data crate's low 32 length bits. The caller owns the sink, the
recursive Rust enum and short-circuit propagation of its generic error.

## Shared refusal rows and formatting

rc_refusal_span publishes a decimal code, first argument and count only
after validating all kinds and the u32 span. rc_layout writes list
punctuation, the six format names and delivery tags. The native probe
compares both modes with the original declaration bodies and checks
the receipt callback after every possible stop. The first Wasm test
build rejected a Lean loop cutpoint in rc_replay_diagnostic. Moving
only the decimal conversion failed again. Splitting the outer scan
from the one-row comparison kept the same cases and passed on all
four executions. No check was suppressed. The preflight rejected both
an early return and an altered successful result for each of 11 ABI
calls. These are test-only changes to generated bindings.
