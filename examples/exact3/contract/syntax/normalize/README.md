# Normalizing a merged syntax tree

The input is a scoped File in the shared postorder document layout in
[PLAN.md](../PLAN.md). The caller owns the source generation and the
backing loans. The normalizer owns its temporary generation, work stacks,
name resolution, synthesis, diagnostics and the lengths of its output.
It takes no references across calls. A fresh call can retry with larger
loans after capacity refusal. Discard the whole attempt on a trap.

| Rust interface | K counterpart | Owner |
| --- | --- | --- |
| normalize_vnext::normalize_merged(&mut File) | cs_normalize_merged | K writes a replacement File or reports the first SyntaxError and the edits completed before it. The parser drops the file on error. |
| EXACT_RM_RESOURCE | CS_EXACT_RM_RESOURCE | K static UTF-8 bytes |
| EXACT_RM_SHAPE | CS_EXACT_RM_SHAPE | K static UTF-8 bytes |
| merge_attrs (parent-visible) | cs_norm_merge | K owns the ordered result, retaining duplicate overrides |
| outcome::rewrite_component_outcomes (parent-visible) | cs_norm_outcomes | K owns scoped bindings, gate use and hoists |
| view::normalize_view_nodes (parent-visible) | cs_norm_view | K owns node lists, expansion and validation |
| view::WITH_STYLE_ALLOWED (private module) | CS_NORM_WITH_STYLE_ALLOWED | K static table |

The parser calls the same normalization entry after declaration recovery
succeeds. The scope pass supplies a merged input. Neither is required to
construct a file for this pass. The oracle and adapter are test scaffolding.
Run ./check.sh with the port environment and RUST_TREE pointing at Exact3.
Use ./check.sh build without Rust and ./check.sh bench for paired samples.

## Calling convention

Start with the live prefixes of a checked CsTree and an in-range File
row. Use UTF-8 recorded by the builder and distinct occurrences for
mutable subtrees, as in the owned Rust input. The pass reads child IDs
in postorder. It trusts the input schema, text and spans. It checks the
root ID and kind. Callers with raw bytes must go through the checked
builder first.

Supply a u64 scratch slice and separate writable slices for rows,
payloads, ranges, kinds, edges, bytes and eight u32 length words.
The length layout and status codes are in [NOTES.md](NOTES.md).
Capacity failure leaves the lengths untouched. Discard temporary
contents of every other output on failure and retry from the original
source generation. K computes the list growth, all offsets and the
publication point. The caller owns backing storage, retries and release.
The adapter doubles the backing sizes, capping each independently at
u32::MAX. An unrepresentable source, allocation failure for a work or
output loan, or exhaustion at that ceiling returns the adapter error
`syntax-normalization-capacity` with the original File untouched.
This storage error is separate from Rust language diagnostics.

The adapter converts NameSpans.vnext and retains unrelated caller
location tables. It passes private expression occurrence IDs with
spans. The external differential projects those IDs away on both
sides because the public Rust constructor cannot restore them.
The tree codec and walk schema reader provide test-only wire types.
The production build uses the lead's shared schema and tree builder.
See [research.md](research.md) for what the checks cover.

## Reproduction and sizes

Run the following in this directory with the environment from PORTING.md
and the pinned checkout in RUST_TREE. The script prints a scratch path
and writes evidence.json there. The committed copy records the archive
run and is never overwritten by the check. It requires the pinned
Laser and Lean binaries, Python 3.9 or later, Node, a C compiler, kmutate and the
Rust toolchain and offline dependencies for the reference.

```sh
./check.sh build
./check.sh
./check.sh bench
```

The full check rebuilds and compares the committed vectors before
running the three Laser modes, Wasm, native mutations, both Cargo
suites and the adapter probe. The probe checks the public entry against
a second K archive with one altered diagnostic. A Rust-only overlay
and one discarding K’s result must both fail that assertion. Mutation
results live in oracle/sweep.json and oracle/guards.json. Their hashes
bind the replay sources and input data. The check reuses matching
records and runs stale samples in scratch. A separate instrumented copy records
function and diagnostic reach on the same committed vectors. Its
output must still match. The generated test files stay in the
printed scratch directory. The oracle binding uses the production
sources from sources.txt plus just the required tree and walk routines
in a single module. The native and Wasm graph builds use the lead's
module join order.

The 14 production K files total 1,693 lines. The separate adapter
directory contains 455 lines including the probe and controls. The
remaining oracle programs and check.sh total 2,781 lines, including 436 in
oracle/guards and excluding
data and reports. The scratch adapter module
expands to 1,155 lines
including schema-derived codecs and shared wire support. These figures
exclude compiler-generated bindings. Only the three Rust source rows
are counted as coverage.

## Audit inputs

The Rust entry accepts a typed File. The driver also generates a million
owned files using a fixed seed, including combinations of failures and
nested nodes. It prints the first differing File, seed and index and
saves its packed form in scratch. Arbitrary invalid UTF-8 cannot be
expressed by the Rust String fields. Tests include empty strings,
non-ASCII text, line breaks, NUL and other control characters.

There is no floating-point arithmetic producing NaN in normalization.
A NaN in the input is data. Tests specify its bits and require them
to survive copying, as they do for both signed zeros. The grid predicate
rejects NaNs and the style equality predicate treats them as unequal.
The Rust size conversions reject out-of-range lengths before the ABI.
The driver checks the scratch sizing boundary without allocating a
multi-gigabyte buffer.
