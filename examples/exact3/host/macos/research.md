# macOS host port study

## Executable names

The workload is the literal slugs harvested from defaults_for calls in the
reference sources and tests plus seeded ASCII, Unicode and fallback cases.
A Rust binary links the unmodified crate for the committed vectors. For
timing and the million generated strings, bench.py extracts the same
executable_name method verbatim into a one-field carrier and builds it
with rustc -O. Only this method runs inside the measured Rust loop.
K validates UTF-8 using unmodified base snapshot 006 text.lsrk, filters
bytes into a caller loan and returns the required count. The binding
allocates initialized storage, truncates and checks the result as UTF-8.
A short loan may contain unpublished bytes. No retry is needed at the
tested upper bound of max(name length, 8).

[Six raw pairs](bench.json) alternate process order. 470,000 calls per
sample emitted 3,595,000 bytes. Median Rust and K times were 27.43 ms and
35.16 ms. Median process peak RSS was 2,899,968 and 2,859,008 bytes.
That includes runtime and fixture storage. It cannot isolate allocations.
K was slower in this run. The samples are noisy, lack a same-language
control and do not measure a complete build. Keep the shipping path.

The test SDK is selected from the local package receipt only for Laser
when present. The first test link failed with the macOS 27 SDK. See the
lane blocker log for the diagnostic. No other lane files were modified.

All 94 name vectors from the linked crate and one malformed input passed
on all three arms. The committed two mutations changed results for nine
and six cases. The separate seeded sweep in oracle/config-mutations.tsv
rejected 40/40. The first rustc invocation reported E0463 because retaining
one artifact per crate name dropped alternate versions from the search
path. Keep every dependency directory in Cargo's artifact stream.

## Swift and C output

The linked harness uses the original private modules through Rust path
attributes. It compares both outputs for all 64 emitter combinations of
worker, store, Ibex, workspace, modules and discard, all eight native view
combinations, four reader combinations and four update combinations. Twelve
launch lists check grammar, duplicates, order, capitalization and empty
fallback. The first run failed two reader comparisons on every arm because
one closing brace was missing in the rule list. Restoring the byte made
267 tests pass. Empty loans and exact loans must report the same size.

The Swift and header source fragments are committed as K byte literals.
The missing Apple tool constants HEADER and VIEW_ONLY_ACK are embedded in
native_views.lsrk. The two webview policy constants are embedded in
reader.lsrk with the Mac script policy applied. These inputs are constant
at this pin. Any replacement must still match the unmodified emitters.
No host file is opened by K during generation. Repeated sizing and copying
are extra costs, especially for Swift. Timing above covers names only.

## Whole link generation

The joined K sources emit the two files from immutable selected-plan facts.
The projection order lives in oracle/adapter/flags.rs. All 257 native pairs
matched the linked reference byte for byte, including the all-on and
all-off plans and a seeded mixture with computed and literal font weights.
Two representative pairs also replay on every K arm. The compact native
mutation screen compares lengths and FNV checksums of those same 514
outputs. The normal oracle always compares full bytes before recording a
checksum. The random flags stress combinations beyond admitted plans.
They cannot measure whether plan selection itself is correct.

Local stand-ins include the Apple tool captured clock and shown bindings,
header fragments, clipboard and carrier declarations, scene flag constants,
web policy, schema and contract constants, and static Swift source fragments
included by the pinned emitters. These are fixed in K at this pin. The build
uses no Rust source to recover them. Number formatting is from base 006.
The projected archive piece and the input object graphs are still Rust.
A native scroll precondition failed even on the stock test binary. An early
CLI run hit a Unix socket path limit under the nested target directory.
Use the shorter scratch parent for subprocess temporary directories.

## Metadata and host effects

The plist renderer matched Rust on 32 combinations, exercising Unicode, all
five XML entities, workspace options, multiple schemes and small fractional
dimensions. Additional vectors carry 40 window outcomes including signed
zeros, subnormals and non-finite payloads, 49 identity outcomes and 18 store
outcomes. Metadata, original names and emitter vectors together passed 413
three-arm checks. Workspace serialization and the optional menu fragment
are Rust inputs. Apple tool refusal guidance is a local constant table.
The code joiner normalizes indentation for base 006 digest and removes
imports from the joined stream while leaving all vendor files unchanged.

Publication takes a pending operation, a count of completed renames and a
sticky failed-restore bit. Host replies cannot skip an earlier rollback.
A failed restore retains staging for recovery. Directory enumeration and
metadata preflight are still Rust. The disk-image loop projects the result
of try_wait and elapsed nanoseconds. K decides sleep, exit or kill and wait.
The shim uses saturation above u64 nanoseconds. Digest now uses base 006
SHA-256 and radix. The prebuilt adapter reads the complete file into memory
instead of streaming. Large files above the slice limit remain unsupported.
The name timing says nothing about this memory regression.

## Manifest and providers

The sorted object tape from base 006 ends at the closing brace. A first
lookup loop incorrectly treated the document length as the only terminator
and hung in the optimized test. Checking the token at the next offset fixed
it. The regression covers escaped names, last-key-wins, precedence of null,
launch handler ordering, duplicate worlds and trailing junk. K selects
the offsets of 20 fields and two derived decisions. The adapter still
uses Rust deserialization for selected subtrees and for original error
wording. It lends one u32 per source byte. An invocation does not retain
borrowed input.

Provider selection consumes two length-prefixed lists and a bit per source.
It keeps manifest order, reports the first unrecognized native source by
index and distinguishes a store-only product, compilation and a missing
provider. Bytecode, package resolution and contract declarations remain
external. Reader source classification precedes canonicalization. Resource
name checks consume an ICU-folded key from Rust. This is a real external
dependency, including normalization on case-sensitive filesystems.

The second overlay replaced links.rs on disk. One source-text test then
reported a missing areaScroll.writingSettings line, even though the emitted
links agreed. The new overlay keeps that path untouched and redirects the
module to k_links.rs. It must be counted as an original source assertion,
not evidence about K runtime behavior.
