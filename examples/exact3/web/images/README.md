# Web image and media group

[Coverage](coverage.csv) applies only to the five image-group paths.
The K implementation owns header parsing, layout policy, media generation,
dynamic reachability, request transitions and cache decisions. The parent
still supplies plan facts, expression lowering and persistent storage.
See [NOTES.md](NOTES.md) for wire formats and handoff to nodes and output.

| Rust | K entry | State and lifetime |
|---|---|---|
| img_dims::decode | web_img_dims_decode | Borrow header bytes. Return width in the high word and height in the low word, zero for absent |
| ImgPolicy { dims, auto_css }, resolve | WebImgPolicy, web_img_dims_resolve | A site borrows the plan, source and dimension map. The result holds two dimensions and a CSS selector |
| auto_css, html_attrs, js_attrs | web_img_dims_write | Site owns the selected CSS, HTML or JS output prefix |
| FileKey, Stamp { key, len, is_dir }, Stamp::read | web_assets_stamp, six u64 words | The host supplies metadata. Asset owner retains identity, time, size and directory bit |
| Fingerprint { digest, published_path, dims } | web_assets_inspect, web_assets_digest | Collector owns digest, path and three states of dimensions, then transfers to DevSession |
| Fingerprint::installed, Fingerprint::reuse | web_assets_install, web_assets_reuse, web_assets_installed | Output owns the published file. Only a successful stamp check admits linking |
| Cache, Collected { files, fingerprints, reads, hashed }, collect | web_assets_binding, web_assets_walk, web_assets_collect, web_assets_begin, web_assets_advance, web_assets_error, web_assets_commit | Attempt owns sources, visited sets, pending reads and draft cache. Discard on failure. DevSession retains the accepted cache |
| Collected::dims, Collected::urls | web_assets_dims, web_assets_urls | Immutable maps copied to plan facts |
| hashed_path, fingerprint | web_assets_hashed_path, web_assets_fingerprint | Collector owns path and ordered digest input. Publication holds the outer digest state |
| url, url_for | web_assets_url, web_assets_url_for | Borrow source and asset map, return bytes to the caller |
| Media { enabled }, Media::detect, Media::init, Media::enabled | web_media_read, enabled bit | Scan node tags. Return enabled delta for facts and census |
| row_field | web_media_next, web_media_literal, web_media_quote, web_media_row | Row owns ordered property output and propagates lowering or URL failure |
| runtime, wire, after_patch | web_media_runtime, web_media_wire, web_media_after_patch | Transaction owns the final script. K selects and assembles the media contribution |
| push_adopt_hooks, push_row_hooks, retire_surface_hooks | web_media_hooks | Caller owns the hook prefix and native views flag |

## Boundaries

The joined image module uses the unchanged web types and base 006 files.
Only the adapter needs the second library assembled from vendored plan
sources. It calls plan_code_iter and plan_is_literal at runtime. Stock
harvest instead uses the original Rust instructions and predicate.

K stores abstract values and projected paths in local arenas. Branches
share immutable stack links. The queue, visited keys, action writes,
per-flow ordering and scratch storage die at the end of one walk. K
deduplicates source names, checks paths and creates an explicit sequence
of requests. The host resolves a path, reads metadata or reads bytes and
returns a completion. Cancellation invalidates the epoch. On retry the
caller uses a fresh epoch, retaining only earlier accepted entries. The
adapter is synchronous. A negative writer result publishes no prefix.

The assets row stays partial. The integration adapter translates Rust
plan data, including resource values, nested field paths, scope and
handler metadata. It calls sibling projection and lowering, stores
accepted fingerprints and file blobs in Rust maps, and feeds ordered
K frames to the publication owner's SHA-256 stream. Stamp reads and
hard links are host calls. The borrower supplies an admitted plan,
UTF-8 sources and immutable lookup tables. This is not a general reader
for untrusted plan rows. Path containment was exercised with Unix paths.
The Windows timestamp conversion has a K test, without Windows host IO.

Media acceptance of literal URLs belongs to props. The adapter returns
the existing Rust static strings by byte equality for auto_css and
after_patch. K produces the bytes on each call. The private JS source
is committed data from web/src/media.js. The adapter does not generate
the K code or expected answers at build time.

## Checks

From this directory use the tool environment in [PORTING.md](../../PORTING.md).
Set RUST_TREE to the pinned checkout and run ./check.sh. It runs the
stock harvest, three-arm replay, native generated comparison, Wasm
headers, targeted mutations, kmutate, linked focused tests, the real
dependent and all web targets. It writes evidence.json and exits nonzero
on integration failures. Scratch holds both disposable Rust workspaces.
A Linux offline runner denies Internet sockets. Twenty-plus large
executables need not coexist. The web tests are enumerated by Cargo
metadata, run in batches of six, and their scratch binaries retired.
No test expectations change. Explicitly ignored cases retain Cargo's
normal behavior, with an extra focused run including the hints matrix.

| Command | Scope |
|---|---|
| ./check.sh k | Native and wasm32 Lean builds and native plan helpers, no Rust tree |
| ./check.sh replay | Three-arm laser test on committed vectors |
| ./check.sh vectors | Regenerate in scratch, compare committed bytes and run all differential checks |
| ./check.sh harvest | Intentionally update the committed vectors from Rust |
| ./check.sh seeds | Reject 36 named faults after a passing unchanged control |
| ./check.sh mutations | Sample 40 faults per implementation file with seed 41 |
| ./check.sh linked | Focused unmodified libtest cases and root-assets |
| ./check.sh full | Linked plus exact-session-verify and exact-static-web |
| ./check.sh docs | Retry an E0463 doctest failure after nested CLI builds finish |
| ./check.sh control | Separately reproduce the six dependent failures using stock Rust and a separate Cargo target |
| ./check.sh evidence | Check matching pins and K digest, audit survivors and combine stage outputs |
| ./check.sh bench | Print five alternating pairs and write baseline.json |

The two test files remain Rust. No shipping files change. The group has
1,389 production K lines before vendoring. Scaffolding counts for zero
port lines. The Rust adapter has 833 lines, including 206 lines of plan
transport. The Rust oracle has 487 lines. K test helpers have 664 lines.
Shell, Python and JS harnesses including check.sh have 711 lines. Counts
exclude vectors, logs, generated files in scratch and vendored sources.
