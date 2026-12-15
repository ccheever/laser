# Grants independent audit response

The first audit of `d45a2a5d3` found a request that the K port allowed
after Rust had refused to construct an origin. I marked the three affected
files partial in `30d4b11d3`. The regression inputs landed in `a61aa09eb`
before any implementation fix. With one event per test the prior K code
failed 46 of 139 new events. The public API comparison separately showed
the two request differences, the shortened error list for a package named
`app` and four incorrect diffs. The main corrections are in `e86a7aec9`,
`fa59850e9` and `3d820ce97`.

## Second audit

The Linux reviewer confirmed F1–F9 on revision `aa1a78cb3`. All
5,300,450 comparisons matched Rust. The host lacked `wasm-ld`, so
the reviewer ran the remaining stages separately. These figures are
independent of the local checks below.

| Gap | Change | Check |
|---|---|---|
| G1 · N10 | Compare `LocalNetwork` against typed HTTPS subdomain targets with and without a final dot. | Events 1513–1521 cover `local.`, `printer.local.`, invalid empty labels and unrelated names. Seed 106 removes the dot trim and fails at 1514. |
| G2 · N5 | Pass both typed policies and the graph through `gr_typed` and `gr_diff`. Compare every rendered entry, emptiness and approval to Rust. | Events 1526–1533 cover package additions and removals with empty operation or method sets and changes in existing packages. Seed 107 forces `whole: false` and fails at 1526. |
| G2 · N7 | Replay the word and biometry decision for every `Policy::ALL` member. | Events 1522–1525 cover IDs 1–4. Seed 108 drops ID 1 and fails at 1522. |
| G3 · Rust fallback | Verify the staged contents and required calls for all nine modules. Check the seven full replacements against their templates and original test suffixes. | `ownership.py` rejects each original Rust replacement. It runs the unchanged test binary successfully, then forces an early error at each of 61 K entry points. Each skipped entry must fail an adapter test with its own marker. |

The boundary tests run against both implementations. The application
and dependent builds use the untouched K bindings. The adapter uses
JSON for transporting typed records to K. It has no serde serialization
or deserialization derives for the grants API. The pinned Rust parser
decodes a `serde_json::Value`, so its container depth limit applies to
unknown fields as well. The generator compares the complete returned
values and public error messages, including syntax locations.

## First audit findings and checks

| Finding | Correction | Regression check |
|---|---|---|
| F1. Ignored characters concealed a Punycode prefix | K maps and composes the label first. It recognizes `xn--` in the result and validates the decoded label, including NFC, joining, bidi and disallowed characters. | `origin`, `parse` and `policy` events cover soft hyphen, zero-width space, an internal ignored character, invalid payloads, exact and wildcard grants. The unchanged program in `oracle/adapter/public.inc` tries both fetch operations through the public API. |
| F2. Valid mapped Punycode refused | K decodes the mapped payload, including erased characters and ligature expansion. | The same origin and grant checks cover `xn--9a` followed by soft hyphen and `xn--bcher-kva` followed by ﬁ. The public program compares the latter request to an exact grant. |
| F3. Grant URL cleanup | K checks the written target for forbidden path syntax, trims leading and trailing C0 bytes and spaces, and removes URL tabs and line breaks from the scheme, authority and port. | Grant-line and JSON events include U+001F, U+0001, spaces, tabs, embedded line breaks, the wildcard case and a port split by a tab. |
| F4. Refusal order and wording | K searches the whole target for the wildcard separator, rejects additional stars before checking the path, checks the raw scheme and authority before URL parsing, and distinguishes empty credentials from an empty host. | Replay compares complete texts for `a:b://c`, `1h://a?b`, `x:y://*.example.com`, `https://*.a.com/*`, trailing NUL, both malformed JSON subdomain patterns and `x://@`. Adjacent cases include `x://:@`, `x://a@` and custom schemes with controls. The `sc://@` cases distinguish EOF from a following slash, query or fragment, with `:@` controls. |
| F5. Missing graph errors | A declared package named `app` can participate in privilege checks. K tracks absent importers and marks a non-app importer covered when its privileged edge is allowed. Missing hashes are emitted in key order after edge errors. | The `resolve` events compare full error lists for the missing `z` case, reverse and app edges, present and absent packages, and a cycle alongside a second dependency. The public example constructs a typed package named `app`. |
| F6. Empty operation and method sets | Package additions and removals enumerate all grants. Only comparisons between existing scopes suppress a grant already covered by the other set. | `test_gr_whole_package` checks both directions and the unchanged-scope control. The public example compares the typed diff, emptiness and approval for each of the four changes. |
| F7. JSON syntax diagnostics | K tracks the consumed newline and only closes the matching container. A mismatched delimiter is diagnosed in its current key, value or separator state. EOF after a comma expects a value. | `policy` events include the three reported documents and ten neighboring cases. The native comparison also inserts, replaces and truncates around every byte of three documents, checking 7,524 results. |
| F8. Four accepted mutations | Added Rust observations on both sides of each decision and preserved the four edits as seeds 97–100 of `oracle/mutations.tsv`. | M4 compares HTTP alone, HTTPS alone and both against local network. M6 spans 171.255.255.255, 172.0, 172.15, 172.16, 172.31 and 172.32. M10 compares module m with n for the same operation. M16 compares an unqualified fetch to explicit GET under a GET-only grant. |
| F9. Linux count and symlinked temporary directory | The driver uses a physical temporary directory. Before linking K it runs `cargo test --offline --locked --release -p exact-secrets` on the unmodified tree. The adapter must match both positive reference suite counts on that host. | `oracle/evidence.py` reads both logs and records observed totals. Cargo failures stop the run. This lane ran on macOS arm64. The Linux result awaits the coordinator's rerun. |

## Exhaustive domain checks

The release gate rebuilds the mapping, combining classes, composition
pairs and validation flags with the locked ICU4X and idna_adapter packages.
It compares the resulting file byte for byte with `ucd.lsrk`. The K build
always uses the committed file, including when no Rust tree is supplied.

The compiled native comparison exercises all 1,112,064 scalar values in
initial and medial positions. It checks the complete canonical spelling or
the exact error from the pinned Rust crate. Rust strings cannot represent
the 2,048 surrogate code points. K rejects each corresponding invalid
UTF-8 sequence. Together these cover all 1,114,112 code points.

A further 1,136,367 labels comprise every non-ASCII scalar encoded as a
Punycode payload, all triples from 29 fragments, and 42 length cases.
This found an additional disagreement on `xn--zn7c`, which decodes to
U+FFFD. Four new events failed before the explicit rejection. Four
long-label events also failed before K applied the encoding length limit
only to non-ASCII results. K can stream arbitrarily long ASCII mappings
within the supplied output space. These checks do not enumerate every
possible multi-scalar string.

## Verification

The first clean run stopped at URL comparison 374 of 869. K returned
`origin has no host` for `sc://@/`. Rust returned `empty host` there and
`origin has no host` for `sc://@`. Commit `284d38f14` added 14 observations
before the fix. The previous K failed at event 1396. Commit `a9265c711`
corrected the delimiter check and added mutation 105. On rerun all
869 URL outputs matched Rust byte for byte.

The three native arms agreed on the failing event for each of the
four audit mutations. M4 failed at 1488, M6 at 1478, M10 at 1496 and
M16 at 1493. Mutation 105 failed at 1396.

The full gate is `./check.sh`. See [evidence](evidence.json) for the
compiler and Rust identities, input hashes, actual suite counts and
failure event for every curated mutation. [Research notes](research.md)
describe the file-by-file mutation runs, additional tests and remaining
[equivalence arguments](mutation-survivors.tsv). The Rust adapter still
owns API layout and buffer loans. K makes the decisions at run time.
Shipping Rust and the compiler were left unchanged.
