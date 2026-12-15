# exact-svg-file

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Error { line, message }, Display, Error trait | svg_message, svg_display, status and line | K selects the first failure and its context. Rust materializes the public error. |
| MAX_DEPTH, MAX_ELEMENTS | SVG_DEPTH, SVG_ELEMENTS | K enforces the document bounds. |
| DEFAULT_SIZE | svg_size defaults | K owns both dimensions. |
| Natural { width, height, view_box }, Default, read, size | svg_read and svg_size, optional f32 payloads | K reads the first matching attribute and resolves dimensions. Caller owns the returned metadata. |
| sniff | svg_sniff | K borrows bytes and decides the UTF-8 prefix. |
| natural | svg_natural | K stops at the root tag. Caller discards scratch on failure. |
| xml::Event (Start {name, attrs, empty, line}, End {name, line}, Text), xml::Tokens {events, has_doctype, has_cdata} | svg_xml event stream and flags | K allocates ordered spans and maintains the open stack. The caller owns backing buffers. |
| xml::tokenize, xml::root_tag, xml::decode | svg_xml modes for full, prefix and references | K validates, charges raw style text, decodes entities and publishes only a completed result. |
| parse, lower::lower (reexported limits only) | svg_parse, svg_sheet, svg_cascade and svg_attribute | K tokenizes, cascades and traverses the document, selecting operations and warnings. |
| SvgOp (CreateView, SetProp, SetStyle, SetChildren, AttachRoot) | operation tag, id and typed payload | K orders operations. The adapter materializes kernel types. |
| Document {ops, root, svg, natural, warnings, text, fonts} | svg_parse result | K assigns node and font ids, owns the ordered children and warning budget. Caller releases published results. |
| Document::islands | svg_islands | K checks mask, filter and style membership across the borrowed ops. |

## Run

Set RUST_TREE to the pinned Exact3 tree, EXACT3_PIN to its revision,
LASER to the executable and LASER_PIN or K_PIN to its revision. Supply
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Use Rust 1.100.1. From
this directory run `./check.sh`. Run `./check.sh bench` separately for
the eight paired samples in oracle/bench.txt. The check uses Python 3,
Cargo offline and locked, Node, rustc and cmp. It keeps generated ABI
bindings and a disposable copy of Exact3 under CARGO_TARGET_DIR/svg-check.
The K build joins only committed K sources in oracle/parts.py order.

The oracle harvests the Rust results first. It replays compact vectors on
optimized native, sanitizer, Pilot and Wasm builds. Full debug dumps stay
in scratch. The check compares their bytes and records a SHA-256 per
document in oracle/documents.sha256. It replaces the SVG bodies only in
the copy, checks the original three inline test modules are intact, then
runs exact-svg-file and contract-lower. The nonzero mutation exit is
required. Each named edited test must fail. Scaffolding comprises 1,695
harness lines and 790 adapter lines, excluding generated bindings, the
shell entry point, vectors and the original Rust public types and tests.

## Storage and request boundary

Inputs and offsets must fit u32. The caller lends disjoint, zeroed
backing arrays, keeps the source alive, and releases everything at
the end of the call. K controls the committed lengths, allocation of
entries, indexes, traversal, budgets, refusal codes and request order.
Status 1 on parsing or matching requests more space. Throw away the
attempt and retry with larger buffers. A sheet append retains the
previously published prefix. Drop unpublished results on a trap.

An XML row has six words. Names index the original source and values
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

    kmutate css.lsrk --root . --run 'python3 oracle/recheck.py css' --timeout 35 --out "$TMPDIR/css.tsv"

With a stem, recheck joins the corresponding test families and their
dependencies. A single K entry returns the ordinal of the first failure
or zero. Without a stem it runs the full three-arm replay. Raw samples
in oracle/km record what the tests missed before follow-up. Some early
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
