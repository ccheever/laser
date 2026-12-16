# Seeded documents

Run `./check.sh` from this directory with the parent environment. The
`replay` argument needs only the committed test vectors and K tools.
The native differential also rebuilds the pinned Rust binary modules.
The parent check substitutes the generator in the original corpus tests.

| Rust item | K entry |
|---|---|
| Family::for_seed, minimum_admitted, refusal, Display | lc_generate_family, lc_generate_minimum, lc_generate_refusal, lc_generate_family_name |
| Family::strata, scenario, stratum | lc_generate_strata returns the count. lc_generate_scenario and lc_generate_stratum select and write a label. |
| Random and generate | lc_generate_generate owns SplitMix64, ordered insertion, wrapping, shuffling, track lists and the complete traversal. |
| scenarios and columns | lcg_wrapping through lcg_deep and lcg_columns |
| style_families::document and probe_refusal | lcg_styles and lc_generate_probe_refusal |
| variety | lc_generate_population builds an entire set and returns distinct HTML, layout shape and topology counts |

The API takes a seed, a disposable i32 workspace and an output slice. Retry
with larger buffers on -1. A seed outside the two declared sets gives -2.
One successful call transfers a preorder tape. The node prefix is depth,
element, width, height, text length and the UTF-8 bytes, one per word. A
property has kind, tag, a, b, payload length and payload. A -1 ends that
node. The payload uses the styles track or byte encoding. The adapter
translates these tags into borrowed Rust types and releases both buffers.
For refusal analysis pass nine words per level. Codes 1 through 6 mean
button-content-layout, button-text-font, line-clamp, line-clamp-visible,
webkit-box and float-after-inline. Zero permits a read.

For population counts, pass a corpus index and a set index. The generator
chooses the seed range and writes the three counts together. The caller
can retry a short work slice (-1), byte pool (-3) or hash table (-4).
An invalid range returns -2. The caller must discard the draft after
any error. The three output words remain untouched on failure.

The [parent table](../README.md#scaffolding) counts adapter, recorder,
replay and driver lines. Run `./check.sh` for all native and Wasm sets,
including comparisons with the Rust generator and adapter fault checks.
