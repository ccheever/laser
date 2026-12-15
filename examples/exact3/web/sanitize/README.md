# Web sanitizer

This group owns the synchronous operations in `web/src/sanitize.rs`.
The caller lends disjoint UTF-8 input and writable byte slices, retains
their storage and publishes exactly the returned prefix on success.
K validates the loans, chooses every byte, tracks capacity, decides the
first refusal and releases all local state before returning. Negative
results publish nothing. Retry with a larger buffer after −1. Malformed
UTF-8 returns −2 and an invalid tag returns −3. There are no retained
handles, suspension points or host effects.

| Rust item | K counterpart | Owner and result |
|---|---|---|
| escape_inline_script | web_escape_inline_script | Web writes JS escapes |
| escape_inline_style | web_escape_inline_style | Web writes CSS escapes |
| image_runtime_js | web_image_runtime_js | Web writes the image guard |
| media_runtime_js | web_media_runtime_js | Web writes the media guard |
| href_runtime_js | web_href_runtime_js | Web writes the href guard |
| route_href_runtime_js | web_route_href_runtime_js | Web writes the route guard |
| wrap_fragment_href (crate) | web_wrap_fragment_href | Web checks the single hook and writes the wrapper or reports the hook error |
| fragment_href_runtime_js | web_fragment_href_runtime_js | Web writes the wrapped route guard |
| DynamicSanitizeRefusal | WebDynamicSanitizeRefusal | Shared declaration, Web selects tag 0 ForbiddenTag, 1 NestedSvg, 2 ForbiddenAttribute, 3 UnsafeReference, 4 InvalidLocalId, 5 UnsafeCssValue |
| DYNAMIC_SVG_CORE_TAGS | WEB_DYNAMIC_SVG_CORE_TAGS | Web immutable ordered table |
| DYNAMIC_SVG_LOCAL_DEFS_TAGS | WEB_DYNAMIC_SVG_LOCAL_DEFS_TAGS | Web immutable ordered table |
| MATHML_CORE_TAGS | WEB_MATHML_CORE_TAGS | Web immutable ordered table |
| admit_dynamic_svg_tag | web_admit_dynamic_svg_tag | Web checks tag and root depth |
| namespace_svg_def_id | web_namespace_svg_def_id | Web checks ID and writes namespace |
| svg_local_ref | web_svg_local_ref | Web writes the local reference |
| admit_dynamic_svg_attr | web_admit_dynamic_svg_attr | Web checks name before value |
| admit_dynamic_css_value | web_admit_dynamic_css_value | Web checks length, characters and compact tokens |
| admit_mathml_tag_and_attr | web_admit_mathml_tag_and_attr | Web checks tag, optional name, then CSS |
| UrlSink | CtUrlSink | Contract types owns Href, ImageSrc, MediaSrc and SvgHref in order |
| UrlRefusal | CtUrlRefusal | Contract types owns ForbiddenScheme, DisallowedDataUrl, SchemeRelative, UndeclaredScheme and ControlCharacter |
| admit_url_scheme | ct_admit_url_scheme | Contract types checks URL and returns refusal bytes |
| allowed_schemes | ct_allowed_schemes | Contract types writes ordered CSV |
| allowed_schemes_pattern | ct_allowed_schemes_pattern | Contract types writes regex bytes |
| runtime_safe_href_js | ct_runtime_safe_href_js | Contract types writes safeHref |
| RASTER_DATA_IMAGE_PATTERN | CT_RASTER_DATA_IMAGE_PATTERN via ct_raster_pattern | Contract types owns the constant |

Web writers return i64 lengths. Admission returns zero on success.
Domain errors use −4 minus the shared refusal tag. URL reexports use
the dependency ABI with a status in the high word and length in the low
word. Custom schemes use concatenated bytes and u32 exclusive ends.
The first two entry points take `raw` and `edit dst`. The SVG attribute
entry takes `attr` and `value`. All four inputs are byte slices.

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the port environment.
The baseline workload is inline script escaping of mixed text and raw
text delimiters with owned output. Compare elapsed time in alternating
pairs and count allocated bytes. This is a baseline only.

The script slice uses base snapshot 006 for UTF-8. Its Rust oracle is
12 lines, benchmark 78 and adapter 29. None count toward the port.
