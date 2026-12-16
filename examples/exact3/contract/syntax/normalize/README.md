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
The test adapter grows all loans together by doubling.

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
and writes the final results to evidence.json. It requires the pinned
Laser and Lean binaries, Python 3, Node, a C compiler, kmutate and the
Rust toolchain and offline dependencies for the reference.

```sh
./check.sh build
./check.sh
./check.sh bench
```

The full check rebuilds and compares the committed vectors before
running the three Laser modes, Wasm, native mutations, both Cargo
suites and the adapter probe. The generated test files stay in the
printed scratch directory. The oracle binding uses the production
sources from sources.txt plus just the required tree and walk routines
in a single module. The native and Wasm graph builds use the lead's
module join order.

The 14 production K files total 1,704 lines. The separate adapter
directory contains 331 lines including its test and installer. The
remaining oracle programs and check.sh total 1,628 lines, excluding
data and reports. The scratch adapter module expands to 1,104 lines
including schema-derived codecs and shared wire support. These figures
exclude compiler-generated bindings. Only the three Rust source rows
are counted as coverage.
