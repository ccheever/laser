# Web image and media group

[Coverage](coverage.csv) applies only to the five image-group paths.
The K implementation owns header parsing, layout policy, media generation,
resource decoding, dynamic reachability, request transitions and the
cache index. The parent supplies plan facts, expression lowering and
storage that survives publication.
See [NOTES.md](NOTES.md) for wire formats and handoff to nodes and output.

| Rust | K entry | State and lifetime |
|---|---|---|
| img_dims::decode | web_img_dims_decode, web_img_dims_window | Borrow header bytes. Return width in the high word and height in the low word, zero for absent |
| ImgPolicy { dims, auto_css }, resolve | WebImgPolicy, web_img_dims_resolve | A site borrows the plan, source and dimension map. The result holds two dimensions and a CSS selector |
| auto_css, html_attrs, js_attrs | web_img_dims_write | Site owns the selected CSS, HTML or JS output prefix |
| FileKey, Stamp { key, len, is_dir }, Stamp::read | web_assets_stamp, six u64 words | The host supplies metadata. Asset owner retains identity, time, size and directory bit |
| Fingerprint { digest, published_path, dims } | web_assets_inspect, web_assets_digest, web_assets_chunk, web_assets_finish | Collector owns digest, path and three states of dimensions, then transfers to DevSession |
| Fingerprint::installed, Fingerprint::reuse | web_assets_install, web_assets_reuse, web_assets_link, web_assets_installed | Output owns the published file. Only a successful stamp check admits linking |
| Cache | web_assets_index, web_assets_lookup | DevSession retains the immutable K index, name pool and payloads in key order |
| collect_value_assets | web_assets_resource | Decode one borrowed plan value and append linked field paths and text to the draft |
| Collected { files, fingerprints, reads, hashed }, collect | web_assets_binding, web_assets_walk, web_assets_collect, web_assets_begin, web_assets_advance, web_assets_error, web_assets_commit | Attempt owns sources, visited sets, pending reads and draft cache. Discard on failure. DevSession retains the accepted cache |
| Collected::dims, Collected::urls | web_assets_dims, web_assets_urls | Immutable maps copied to plan facts |
| hashed_path, fingerprint | web_assets_hashed_path, web_assets_fingerprint | Collector owns path and ordered digest input. Publication holds the outer digest state |
| url, url_for | web_assets_url, web_assets_url_for | Borrow source and asset map, return bytes to the caller |
| Media { enabled }, Media::detect, Media::init, Media::enabled | web_media_read, enabled bit | Scan node tags. Return enabled delta for facts and census |
| row_field | web_media_next, web_media_literal, web_media_quote, web_media_row | Row owns ordered property output and propagates lowering or URL failure |
| runtime, wire, after_patch | web_media_runtime, web_media_wire, web_media_after_patch | Transaction owns the final script. K selects and assembles the media contribution |
| push_adopt_hooks, push_row_hooks, retire_surface_hooks | web_media_hooks | Caller owns the hook prefix and native views flag |

## Boundaries

The joined image module uses the unchanged web types and base 006 files.
A separate library combines plan/resource.lsrk, plan/stream.lsrk,
the plan modules, base helpers and the Contract K image validator. The adapter calls plan_code_iter,
plan_is_literal and web_assets_resource at runtime. Stock harvest uses
the original Rust instructions, predicate and value decoder.

K stores abstract values and projected paths in local arenas. Branches
share immutable stack links. The queue, visited keys, action writes,
per-flow ordering and scratch storage die at the end of one walk. K
deduplicates source names, checks paths and creates an explicit sequence
of requests. The host resolves a path, reads metadata or reads bytes and
returns a completion. Cancellation invalidates the epoch. On retry the
caller uses a fresh epoch, retaining only earlier accepted entries. The
adapter is synchronous. A negative writer result publishes no prefix.

K sorts names by UTF-8 bytes and input position, selects first occurrences
in encounter order and builds a sorted index of the accepted cache. The
adapter keeps the name pool, index and Rust projection of the payloads
alive for DevSession. K finds both immutable and mutable lookup slots.
The parent receives its own Rust maps for published bytes, dimensions
and URLs. K produces the ordered frames fed to the parent's live digest.
K also controls the stat and hard-link sequence for reusing an artifact.
The host owns path handles, raw I/O errors and file system calls.

The graph receives frozen sibling facts such as expression lowering,
handler metadata, scope and stdlib arity. K decodes initial and placeholder
values directly from plan bytes. The other plan rows are trusted inputs
from an admitted plan. The byte ABI uses u32 lengths. Path containment
was exercised with Unix paths. Windows identity conversion has synthetic
coverage only.

The adapter uses 1 MiB windows for asset hashing above that size and
for decoding files beyond the u32 slice limit. K chooses the next JPEG
offset and carries SHA-256 state across windows. File sizes, hash offsets
and read completions use u64. The host still reads a whole file into
memory. Individual plan, name, text and destination slices remain bounded
by the u32 ABI. See [the audit response](AUDIT-RESPONSE.md) for limits.

The disposable linked build also routes Contract check_value calls
through the upstream K cl_images_check_value. The adapter serializes
borrowed syntax and the allowed vocabulary. The validator chooses the
branches, checks the values and writes diagnostics. All four original
image hint cases call it. Schema lookup and unrelated Contract checks
remain with their owner.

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
| ./check.sh seeds | Reject 47 named faults after a passing unchanged control |
| ./check.sh mutations | Sample 40 faults per implementation file with seed 41 |
| ./check.sh linked | Focused unmodified libtest cases, root-assets and per-entry K bypass trials |
| ./check.sh full | Linked plus exact-session-verify and exact-static-web |
| ./check.sh docs | Repeat web targets affected by a full disk and retry rustdoc after E0463 |
| ./check.sh control | Separately reproduce the six dependent failures using stock Rust and a separate Cargo target |
| ./check.sh evidence | Check matching pins and K digest, audit survivors and combine stage outputs |
| ./check.sh bench | Print five alternating pairs and write baseline.json |

The two test files remain Rust. No shipping files change. The group has
1,659 production K lines before vendoring, including 98 in the separate
library. Scaffolding counts for zero port lines. The Rust adapter has 1,059
lines, including 182 of plan transport. The Rust oracle and probes have
1,004 lines. K test helpers have 896 lines. Shell, Python and JS harnesses
including check.sh have 1,142 lines. Counts exclude vectors, logs,
generated files in scratch and vendored sources.

## Malformed SVG progress

K returns where Rust does not terminate on an SVG header with `>` at
an attribute-name position. A malformed quote can admit this byte into
the opening tag body. The Rust scanner then repeatedly reads the same
byte. K advances and returns 2 by 3 for `<svg x="1" a">" width="2" height="3">`
and no dimensions for `<svg b'c width=5>' height=3>`. The two
[progress vectors](oracle/svg-progress.tsv) run in all three K arms.
Each Rust input runs in its own process with a two-second timeout after
startup. These two cases are excluded from equality counts.
