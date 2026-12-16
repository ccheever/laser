# exact-svg-file

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Error { line, message }, Display, Error trait | svg_message, svg_display, status and line | K selects the first failure and its context. Rust materializes the public error. |
| MAX_DEPTH, MAX_ELEMENTS | SVG_DEPTH, SVG_ELEMENTS | K enforces the document bounds. |
| DEFAULT_SIZE | svg_size defaults | K owns both dimensions. |
| Natural { width, height, view_box }, Default, read, size | svg_read_attr, svg_read and svg_size, optional f32 payloads | K reads the first matching attribute and resolves dimensions. Caller owns the returned metadata. |
| sniff | svg_sniff, svg_head_cut, svg_long_head | K borrows bytes and decides the UTF-8 prefix. |
| natural | svg_natural | K stops at the root tag. Caller discards scratch on failure. |
| xml::Event (Start {name, attrs, empty, line}, End {name, line}, Text), xml::Tokens {events, has_doctype, has_cdata} | svg_xml event stream and flags | K allocates ordered spans and maintains the open stack. The caller owns backing buffers. |
| xml::tokenize, xml::root_tag, xml::decode | svg_page, svg_decode_cut, svg_relocate, svg_portions and svg_xml modes for full, prefix and references | K validates, charges raw style text, decodes entities and publishes only a completed result. |
| parse, lower::lower (reexported limits only) | svg_parse, svg_sheet, svg_cascade and svg_attribute | K tokenizes, cascades and traverses the document, selecting operations and warnings. |
| SvgOp (CreateView, SetProp, SetStyle, SetChildren, AttachRoot) | operation tag, id and typed payload | K orders operations. The adapter materializes kernel types. |
| Document {ops, root, svg, natural, warnings, text, fonts} | svg_parse result | K assigns node and font ids, owns the ordered children and warning budget. Caller releases published results. |
| Document::islands | svg_islands | K checks mask, filter and style membership across the borrowed ops. |

## Run

Set RUST_TREE to the pinned Exact3 tree, EXACT3_PIN to its revision,
LASER to the executable and LASER_PIN or K_PIN to its revision. Supply
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Use Rust 1.100.1. From
this directory run `./check.sh`. Run `./check.sh bench` separately for
eight paired samples. The check uses Python 3,
Cargo offline and locked, Node, rustc and cmp. It keeps generated ABI
bindings and a disposable copy of Exact3 under CARGO_TARGET_DIR/svg-check.
The K build joins only committed K sources in oracle/parts.py order.

The oracle harvests the Rust results first. It replays compact vectors on
optimized native, sanitizer, Pilot and Wasm builds. Full debug dumps stay
in scratch. The check compares their bytes and checks the SHA-256 of each
document against oracle/documents.sha256. It replaces the SVG bodies only in
the copy, checks the original three inline test modules are intact, then
runs exact-svg-file and contract-lower. The nonzero mutation exit is
required. Each named edited test must fail. Scaffolding comprises 2,398
harness lines and 946 adapter lines, excluding generated bindings, the
shell entry point, vectors and the original Rust public types and tests.

Run `./check.sh k-only` with RUST_TREE unset to build both the native
static library and the Wasm module directly from the committed K.
A full run writes `$CARGO_TARGET_DIR/svg-check/evidence.json`.
Benchmark samples go to bench.txt in the same scratch directory.
The tracked evidence.json and oracle/bench.txt are snapshots of a
completed run. Checks leave the source checkout unchanged. The
benchmark measures the benchmark child's peak RSS using getrusage
and converts macOS bytes to KiB. Linux already reports KiB.

The oracle compares committed vectors with fresh Rust answers before
running the K replay. The seeded comparison checks numeric results by
bits, including signed zeros. NaNs compare by class, ignoring payload
and sign. It also checks caller-constructed Natural values.

## Storage and request boundary

Document length is independent of the u32 loan length. The adapter
lends the input to svg_page in 16 MiB pieces for large documents.
K keeps delimiter state across page boundaries. It retains line breaks,
quotes and stylesheet content, skips redundant comment and whitespace
bytes and defers runs of ordinary text. The caller owns the original
bytes until publication. K maps the deferred runs to decoded offsets
after XML validation and selects the spans for each output text range.
Standalone decode cuts only at complete scalar and reference boundaries.
Header-only reads stop at the end of the opening tag. K handles the
different terminators used by sniff and XML. The caller preserves
the first 4096 bytes for the repeated sniff in the root reader.

The compact XML representation, row arrays, individual lexical fields
that cannot be split and diagnostic buffers still use u32 indices.
A compact representation above this limit can still fail. The wide
comparison maps a sparse 4 GiB plus 45 byte document containing text
after a large comment. A second document exercises long text, entities
and CDATA. Small loans from 16 to 128 bytes exercise delimiter splits
independently. The test for scan_capacity checks the limit of one
loan after paging.

Standalone Natural::read borrows one pair at a time and K retains the
seen bits, including invalid first occurrences. Test-only Sheet limits
above u32::MAX lend at most that much credit and keep the unspent
balance in the caller's usize. Its name table and ids must fit u32.

The caller lends disjoint, zeroed
backing arrays, keeps the source alive, and releases everything at
the end of the call. K controls the committed lengths, allocation of
entries, indexes, traversal, budgets, refusal codes and request order.
Status 1 on parsing or matching requests more space. Throw away the
attempt and retry with larger buffers. A sheet append retains the
previously published prefix. Drop unpublished results on a trap.

An XML row has six words. Names index the XML tape and values
index the decoded buffer. Each twelve-word lowering record carries an
operation, node id, payload, event and spans, parent id, sibling and
child links, flags and stack link. Process sheet requests before nodes.
A node requests a cascade over its attributes, then a typed property or
kernel style request for each winning entry. K chooses numeric retries,
fixed overflow rows, inherited weight, font ids and patch publication.
Tree errors appear in the stream after preceding requests so the first
failing request wins. The containing Document becomes visible only after
the last successful request.

Rust provides buffer growth, the public Strings, Vecs, enum layouts and
trait glue, and calls the existing exact-kernel-style dependency for the
typed StyleProps setter and mask observations. That dependency's grammar
is outside this port. Its complete K setter is unavailable. The adapter
passes success and the resulting weight back to K. The test-only Sheet
adapter exposes borrowed block views for the private Rust assertions.
No Rust XML parser, stylesheet matcher, cssparser tokenization or
original SVG lowering routine runs on the adapted document path.

## Mutation and differential checks

To sample one file under the same environment, substitute the stem of
any implementation file for css in this example. The replay uses the
sources and committed vectors of the current copy.

    kmutate css.lsrk --root . --max 40 --jobs 1 --fast 'python3 oracle/recheck.py css' --run 'python3 oracle/recheck.py' --out "$TMPDIR/css.tsv"

With a stem, recheck joins the corresponding test families and their
dependencies. A single K entry returns the ordinal of the first failure
or zero. Without a stem it runs the full three-arm replay. Raw samples
in oracle/km record what the tests missed before follow-up. The
latest samples for natural, values, XML and pages are in oracle/km/audit7.
The full check verifies the SHA-256 manifest for the current compiler,
source, vendor files, replay, inputs and four TSV files. Earlier samples
are recorded separately under their original compiler pins. Some early
samples used the three-arm command on the selected families. The table
in mutation-survivors.tsv explains the equivalent edits. The regular
check exercises the remaining edits, including timeouts, in isolated
test functions. Where the raw log omits the column, the replay checks
each candidate position. The retired alnum table and schema contain
no eligible mutation sites.

The generated example builds the original SVG modules in a separate
crate in scratch. For each of a million seeded cases it compares the
original functions with calls through the adapted library. It checks
sniff, natural, Natural::read and size, XML root_tag, tokenize and decode,
and parse including typed document output, islands and public errors.
Only the byte interfaces receive invalid UTF-8. A separate native check
compares both shared Unicode predicates for every scalar. Ten additional
tests run on both libraries and must all fail when the ten public adapter
methods return early. The negative edits affect only the temporary copy.

The native probes must also record successful returns from K, tagged
by test and XML mode. The same probes on stock Rust first demonstrate
that identical public results alone would miss a fallback. See
AUDIT-RESPONSE.md for the required calls and added boundary vectors.
The build compares all six vendored base files with the latest numbered
snapshot in the checkout. This run uses snapshot 007.

The compiler's version 2 test report must list the selected file as
complete. The checker verifies its path and status totals before
replacing the scratch prefix with `$TMPDIR` in the evidence. Unchanged
mutation samples retain their original pin in oracle/km/update5/compiler.txt.


## Testing whether public entries use K results

The calls test lists ten public probes. The answer control requires
the same list. For each probe a separate process alters one successful
binding reply, then checks the exact public effect. A second process
executes that call and substitutes the answer from the original module.
Each substitution must fail with the original answer visible in the log.
These tests complement the original early-return and ABI marker controls.
