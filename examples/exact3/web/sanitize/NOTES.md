## For the lead

**Audit fix, 2026-12-15: refresh vendored copies of sanitize.lsrk.**
The audit response changed the bodies of `web_escape_inline_script`,
`web_escape_inline_style`, `web_wrap_fragment_href`, the SVG and MathML
admits and their helpers, and added the `*_part` and `*_head` exports.
No existing signature or result changed. `regions/vendor/sanitize/sanitize.lsrk`
and `history/vendor/web/sanitize.lsrk` are older copies, so the joined
build will report them as conflicting declarations until they are
replaced with `sanitize/sanitize.lsrk` unchanged. The imports are the
same five as before.

No shared changes requested. The escapers use (raw: Slice[u8], edit dst:
Slice[u8]) -> i64. The attribute check uses (attr: Slice[u8], value:
Slice[u8]) -> i64. See README for the status codes.

Use sanitize.lsrk and stage the frozen types file plus vendor/base and
vendor/contract as sibling files. The latter provides shared.lsrk and
url.lsrk. The portable library uses the original module imports. In a
combined join include the prerequisites and types once. In particular
the other URL consumers should share the same contract types definitions.

The route, fragment and href writers accept custom: Slice[u8], ends:
Slice[u32], edit dst: Slice[u8]. The image and media writers take only
edit dst. The direct wrapper accepts source and edit dst. On −10 use
web_sanitize_hook_error to obtain the exact diagnostic.

The sanitizer and P1 tests reached rung 2. The source lint in the unit
suite and the regression that evaluates host-dev.js never call K.
The full web run and the stock control failed the same 50 cases
at the same panic locations. The evidence includes their diagnostics.
