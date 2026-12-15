# Web image and media group

The interface below is the implementation target at the Exact3 pin. See
[coverage.csv](coverage.csv) for the subset measured so far. All names
in this table are crate-local in the Rust interface. The sibling groups
provide plan tables, expression lowering and publication.

| Rust | K target | State and lifetime |
|---|---|---|
| img_dims::decode | web_img_dims_decode | Borrow header bytes. Return width in the high word and height in the low word, zero for absent |
| ImgPolicy { dims, auto_css }, resolve | WebImgPolicy, web_img_dims_resolve | A site borrows the plan, source and dimension map. The result holds two dimensions and a CSS selector |
| auto_css, html_attrs, js_attrs | web_img_dims_write | Site owns the selected CSS, HTML or JS output prefix |
| FileKey, Stamp { key, len, is_dir }, Stamp::read | WebAssetKey, WebAssetStamp, web_assets_stamp | The host supplies metadata. Asset owner retains identity, time, size and directory bit |
| Fingerprint { digest, published_path, dims } | WebAssetCache, web_assets_digest | Collector owns digest, path and three states of dimensions, then transfers to DevSession |
| Fingerprint::installed, Fingerprint::reuse | web_assets_installed, web_assets_reuse | Output owns the published file. Only a successful stamp check admits linking |
| Cache, Collected { files, fingerprints, reads, hashed }, collect | WebAssetCache, web_assets_collect | Attempt owns sources, visited sets, pending reads and draft cache. Discard on failure. DevSession retains the accepted cache |
| Collected::dims, Collected::urls | web_assets_dims, web_assets_urls | Immutable maps copied to plan facts |
| hashed_path, fingerprint | web_assets_hashed_path, web_assets_fingerprint | Collector owns path and ordered digest input. Publication holds the outer digest state |
| url, url_for | web_assets_url, web_assets_url_for | Borrow source and asset map, return bytes to the caller |
| Media { enabled }, Media::detect, Media::init, Media::enabled | WebMedia, web_media_read | Scan node tags. Return enabled delta for facts and census |
| row_field | web_media_row | Row owns ordered property output and propagates lowering or URL failure |
| runtime, wire, after_patch | web_media_runtime, web_media_wire, web_media_after_patch | Transaction owns the final script. K selects and assembles the media contribution |
| push_adopt_hooks, push_row_hooks, retire_surface_hooks | web_media_hooks | Caller owns the hook prefix and native views flag |

The two test files remain Rust. No shipping code changes. The test
adapter and harness are scaffolding and count for zero ported lines.

## Checks

Use the environment described in [PORTING.md](../../PORTING.md) and
set RUST_TREE to the pinned Rust checkout. Run ./check.sh and
./check.sh bench from this directory. The baseline workload is repeated
decoding of the harvested headers in the same order, optimized on both
sides. Compare paired elapsed times with a checksum and record peak RSS.
