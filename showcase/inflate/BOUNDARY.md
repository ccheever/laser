# exact2 DEFLATE boundary — Draft, 2026-11-10 UTC

[observed] This survey reads `../_src/exact2` at commit
`c789d844475fdefb1223ad495f445928167cf934`. Corpus extraction uses
`git show <commit>:<path>`, never a build or a mutable fixture from that copy.
The working copy also contains another lane's untracked telemetry; none is used.
All exact2 file/line citations below refer to that commit. `git ls-tree -r
--name-only <commit>` and scoped `rg` searches supplied the path inventory.

## Live paths and their decoders

| Path | Decoder and evidence | Size/framing and ownership |
|---|---|---|
| [observed] Linux/headless PNG, also shared Android image code | `host/linux/Cargo.toml:68–69` pins `png = "=0.18.1"`; `host/linux/src/image/png.rs:397–473` constructs `png::Decoder`, normalizes color, and calls `read_row` repeatedly. `Cargo.lock:1928–1934,4078–4087` pins `fdeflate 0.3.7`. | PNG IDAT is zlib/DEFLATE. The inflater is incremental, preserves 32 KiB of history, and feeds a bounded row sampler. Dimensions/depth/interlace are inspected first (`png.rs:109–165`); the full filtered output size is derivable, but is **not allocated as one buffer**. |
| [observed] Apple image rendering | `host/apple/Sources/ExactKit/RasterImage.swift:415–423` calls ImageIO's `CGImageSourceCreateWithData` and `CGImageSourceCreateThumbnailAtIndex`; the snapshot extension uses the URL equivalent in `ExactSnapshot/SnapshotLeaves.swift:385–392`. | PNG is accepted through the platform codec. ImageIO's internal DEFLATE implementation/version is opaque to this source survey and is **not** the measured Rust incumbent. |
| [observed] Web images | `host/web/canvas2d-glue.js:280–289` constructs `new Image()` and assigns its source; `image-glue.js:71` also uses the browser's `ImageDecoder`. | The browser supplies PNG decoding; its inflater is outside this proposed native C ABI. No browser inflater performance was measured. |
| [observed] Excord gateway | `git ls-tree <commit> apps/excord` is empty; `rg -i 'excord|zlib-stream|fflate|Unzlib' apps llp bun.lock` found no gateway implementation. | **No Excord path or gateway capture exists in this supplied revision.** The earlier LZ4 survey used `e71038b8` and cannot establish current gateway relevance. No live gateway sizes, compression level, or attacker model can be measured here. |

[observed] The dependency implementation is independently readable in the local
Cargo cache. `png-0.18.1/src/decoder/zlib.rs:59–78,108–169,216–256` constructs
`fdeflate::Decompressor`, ignores Adler-32 **by default**, ignores bytes after
stream completion, and tolerates a missing checksum/excess compressed tail once
the image buffer is full. `decoder/unfiltering_buffer.rs:31` sets growth to
8 KiB. These details are not inferred from the presence of `flate2` in a lockfile.
Their compiled Rust source hashes are in [build.json](bench/recorded/build.json).

[observed] The Linux host explicitly ignores PNG text and ICC chunks
(`png.rs:425–426`). Thus their embedded zlib streams are not part of this
host's image path. IDAT concatenation, PNG chunk CRCs, row filters, palette/color
conversion, Adam7 placement, APNG framing and the pixel sampler are distinct
work outside the proposed inflater theorem. ImageIO's handling is opaque.

## Limits, observed assets, and trust

[observed] `host/raster/src/types.rs:5–20` limits an encoded image to **64 MiB**,
the source to **64 Mi pixels**, headers to **256 KiB**, and a decode's peak
reservation to **32 MiB**. There are two running decodes. The limit on a `data:`
URL is **1 MiB of URL text**. `png.rs:73–79,117–140,215–228,272–274` enforces
the input/pixel/header and scratch/peak checks; `workers.rs:401–423` checks
both file and byte-backed inputs before decoding.

[inferred] The maximum legal filtered PNG output implied by the pixel/depth
limits is at most **576 MiB**: at most 8 bytes per source pixel and at most
one filter byte per pixel (each nonempty scanline contains a pixel, also across
Adam7 passes). This is a format-derived upper bound, **not an observed decode
allocation or an end-to-end admitted maximum**. The peak ledger can refuse an
image earlier. A full filtered buffer of that size defeats the current 32 MiB
row-decoding policy even when a sampled destination is small.

| [observed] Inventory of 58 tracked app/test PNGs | Minimum | Median | Maximum |
|---|---:|---:|---:|
| Entire PNG bytes | 123 | 2,639 | 3,096,498 |
| Concatenated IDAT zlib bytes | 66 | 1,460 | 3,072,260 |
| Inflated filtered bytes | 4,830 | 69,828 | 4,718,670 |

[observed] Reproduce with `python3 showcase/inflate/bench/corpus.py` in an
unfrozen copy; the current run refuses to overwrite its manifest. The full
[inventory](bench/recorded/png-inventory.jsonl) and selected-stream
[manifest](bench/corpus.jsonl) retain sizes, dimensions and origins. Duplicate
app/test assets count separately in this inventory. These are repository assets,
**not production traffic frequencies or measured typical user inputs**.

[observed] The 58 PNGs' zlib FLEVEL hints are 0:24, 2:32, 3:2. A hint does not
identify an encoder or an exact compression level; original levels are unknown.
The public corpus uses measured zlib 1.2.12 levels 0/1/6/9. The two archived gzip
fixtures' levels are unknown. There is no gateway-level observation.

[observed] Linux accepts picked `app:/` files, `data:` bytes, and selected
generation assets (`image/assets.rs:91–115`); Apple also accepts HTTP(S)
downloads (`RasterInput.swift:54–83`). These are external trust boundaries;
signed generation verification does not make every image benign. [inferred]
Treat the inflater as exposed to attacker-controlled bytes and expansion ratios.

## Other DEFLATE occurrences

[observed] `host/render/src/encode.rs:131–135` **encodes** gzip at level 6 or 9;
`stream.rs:144–146` encodes level 6. Its gzip decoder occurs in the test helper
`host/render/tests/it/serve.rs:651–658`, not the request path. `Cargo.lock:2011–2018`
also lists `flate2 1.1.10`; that is not evidence that PNG uses it to inflate IDAT.
The two archived `game/bench/results/*.json.gz` corpus members are measurement
artifacts, not an identified live decoding hot path.

[observed] Vendored Hermes build tooling does decode `.tar.gz` with
`flate2::read::GzDecoder` (`vendor/ibex/crates/hermes-lean-sys/build_support.rs:
2024–2027,2264,2381`). At 2010–2022 it hashes a cached archive before opening it.
This is a build/install path with gzip and archive processing, outside a
one-shot IDAT kernel replacement. No production frequency or timing was measured.

[inferred] **The qualifying product target is PNG, not Excord at this commit.**
It needs zlib semantics and currently needs incremental operation. Tier (ii)
can serve bounded small images only after an explicit buffer-budget adapter;
general replacement needs a resumable tier. This lane changes neither product.

## Dated correction — 2026-11-10 UTC

[observed] This survey used an old product branch. Fetched main `0b5ce1a6909ea7453915f05d98b82fdc9c982a65` includes the Excord gateway; see [BOUNDARY-GATEWAY.md](BOUNDARY-GATEWAY.md). The absence of Excord above applies only to the historical pin, not current main.
