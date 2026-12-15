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

The caller supplies `u32`-sized slices. Depth is tested only for
zero, so the adapter maps larger depths to the largest nonzero u32.
The direct fragment wrapper returns −10 on a missing or repeated hook.
`web_sanitize_hook_error` supplies the exact message. Each table is
available as ordered ASCII CSV from `web_sanitize_table` for indices
0 through 2 in declaration order. URL errors with a payload use the
same byte buffer as the other contract type results.

## Reproduce

Source the port environment, set `RUST_TREE` to the pinned checkout
and run `./check.sh`. Cargo runs offline and locked. The script stages
the shared declarations, builds and verifies the native and wasm32
graphs with Lean, relinks the Rust oracle, replays its bytes and
checks the adapter on generated inputs. It also runs the mutations,
the whole web package, exact-session-verify and exact-session-web
with K linked. The result
is [evidence.json](evidence.json). Any failed package leaves a nonzero
exit status even if stock Rust fails the same tests.

| Command | Scope |
|---|---|
| `./check.sh k` | Lean, three-arm replay, Wasm and targeted mutations without the Rust checkout |
| `./check.sh assigned` | Run the three assigned suites, both complete dependent packages and stock failure controls |
| `./check.sh vectors` | Add the Rust oracle, generated comparison, adapter bypass and sampled kmutate |
| `./check.sh audit` | Run the full K mutation sweep with the committed vectors |
| `./check.sh bench` | Print alternating raw pairs for mixed inline script escaping and owned output, including allocation counts |
| `./check.sh capture` | Refresh actual test requests in an instrumented Rust workspace copy, returning the original test exit status |
| `./check.sh harvest` | Refresh the Rust answers for these requests and the extra boundary and seeded inputs |

The test copy changes only the sanitizer and the build link search
path. Rust owns the enclosing publisher, test fixtures and system
operations. The adapter packs scheme inputs, translates tags and owns
the returned String allocation. The four constant definitions come
from invoking K at build time. All functions use K at run time.

Base snapshot 006 is under vendor/base. The contract types declarations
and URL module are under vendor/contract. Sibling imports use the
original file names. Neither dependency is counted as sanitizer code.
The unmodified tests remain in the Rust tree. The oracle parses the
private attribute list and compiles the original private wrapper and
its events helper verbatim. It calls every public operation on the
linked crate. The trace format is documented by oracle/trace.rs and
oracle/vectors.py. The replay compares status and bytes, including
the refusal payload and order of each rendered list.

## Test scaffolding

The Rust oracle and benchmark total 746 lines. The Rust adapter adds
262 lines including constant extraction and binding imports. The K
replay is 135 lines before generating batches. The Wasm runner is 24
lines of JavaScript. Python orchestration uses 689 lines and the shell
entry point uses nine. None counts toward the port. The production
module builds from K and committed data alone. The scripts use the
web lead's Linux socket restrictions and temporary-directory setup,
log reader and failure comparison helpers.

`./check.sh native` rebuilds the two targets, regenerates and checks the
oracle rows and runs the generated input and adapter checks alone. It compares the shared whitespace and control
predicates with the pinned Rust toolchain on every Unicode scalar.
The generated inputs and early returns have separate checks for each
parameterized operation. The two fixed writers also have early-return
checks. Each vector has eight tab-separated fields. The final field
is empty for a result that publishes no bytes.
`./check.sh` preserves package failures in [oracle/failures](oracle/failures)
and repeats failing cases against a clean copy of the Rust checkout.
Stock results never override the original exits. The Linux runner
disables Internet sockets including loopback. Several upstream browser
and session tests require them. Both session packages use the Cargo
target directory for temporary IPC paths because the broker appends
a digest, process ID and timestamp to the socket name.

For the two tests with no adapter calls, [the reproducer](repro/trace.py)
builds a diagnostic using the 14-line K reader in [trace.lsrk](repro/trace.lsrk).
The 25-line Python driver accepts the name of a trace under the check
scratch directory. See [BLOCKERS.md](BLOCKERS.md) for the commands
and the interpretation of the two failed reachability tests.
