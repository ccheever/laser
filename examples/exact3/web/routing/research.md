# Routing research under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Selecting session alternatives

[observed] The standalone harness compiles the unchanged private Rust
function from routes.rs and reads the same instance and session templates
as routes_tests.rs. The first pass agreed on 42 vectors including seed
0x1020abc, empty and multibyte branches. The private test checked truncated
markers, invalid UTF-8, tags and short storage. Rust expects a sound template
and panics on incomplete choices. K returns -3 so the owner can drop the draft.

[observed] [Initial timings](baseline.json) include allocation, the K
boundary and checking its output string. Both reserve 19,552 bytes per
output. Rust also builds two marker strings. K borrows the name and uses
base snapshot 006 for validation. Median paired K/Rust was 13.02 with
middle half 11.88 to 14.96 over 15 samples, 100 calls each. This is a
regression. Rust starts with trusted text and uses optimized substring
search. No matched integrated evidence yet. Keep Rust.

[inferred] Check ASCII runs and consolidate repeated passes on already
validated input before proposing syntax. A negative signed cursor and
explicit byte windows keep publication visible. No new language change
proposed. Astra 6.3, Fable and Neon seats remain open under the lane's
ban on independent review.

## Request transports

[observed] 136 Rust vectors and one misuse test passed all three arms.
Wasm ran all 136 vectors. The wasm runner derives from the web lead's
runner and refreshes its memory view after arena growth. A combined
mutation changed dispatch, choice, request options, attachment and boot.
See evidence.json. The scratch adapter still supplies control fragments,
translates seam errors and drives document publication. Native integration
is separate from the isolated transport oracle. In particular the oracle
checks refusal, without requiring the error message, for malformed
internal templates. Fixed hooks use a checked in-place splice. Callers
reserve room for intermediate bytes, even if the final script shrinks.
An internal 4 KiB carrier workspace covers the pinned variants.

[inferred] Measure the whole publication before tuning copies. The local
byte writer cost is unresolved. Retain the reference, and keep the
language unchanged. Review seats remain open.

## Gates, session selection and launch

[observed] K borrows postorder words, interns equal subterms and holds
conditions on an explicit evaluation stack. A negation flips the way a
branch holds a condition. The route fold precedes that walk. Script
printing uses base snapshot 006 for JSON escaping and number display.
The inline script escapes follow the same order as sanitize. The first
parameter table follows the separate hash and equality checks in the
layout graph example. The adapter encodes plan fields and nested terms.
It supplies typed objects for non-scalar fallback literals via debug text,
which does not prove structural equality of arbitrary values. Record
fields are interned by the adapter. K has no retained Rust references.

[observed] The session has two phases. History supplies scroll bytes
before the first, then finishes retention before the second. A shrinking
choice pass uses one private buffer. The scratch adapter still scans
plan instructions and nodes. The original routes.rs stays available to
the source-contract test through include_str! and the linked body is
routing_linked.rs. The source inspection alone says nothing about the
K implementation. The linked suite reached both phases 61 times in
the 41 active routing tests. All three ignored routed-item tests passed
when explicitly selected. The separate cold-start test also passed.

[observed] Launch K selects resources by gate, page and guard, checks
fetch support, orders origins, builds formatter and source tables and
writes both results. Sibling calls remain in the adapter. The first
published comparison after this step matched the complete 505-file
request fixture matrix, including filenames and bytes. The raw and
Brotli limits failed at the same ten observations on the reference.
This is publication evidence on one corpus. It cannot establish a
whole-file replacement or promise equal error messages.

[inferred] The current bridge pays for repeated string tables, complete
text validation and whole-script copies. Keep Rust. Measure the
integrated path independently of the selector microbenchmark before
considering any cost claim. Prefer a reusable cursor helper and explicit
loops to adding language syntax. No independent review was permitted.
