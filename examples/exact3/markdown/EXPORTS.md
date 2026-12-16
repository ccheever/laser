# Markdown provider for Apple

This interface covers the 41 lines of apple/src/mac_markdown.rs. The
published names, parameter order, action values and record layouts are
fixed. Any incompatible layout will use a new name.

| Exact3 item | K interface | Files to vendor |
|---|---|---|
| Range, Range::new, Range::caret | MarkdownRange, md_range_new, md_range_caret | markdown.lsrk and markdown_core.lsrk |
| wire::style | md_wire_style | Same two files |
| wire::edit | md_wire_payload and md_wire_edit | Same two files |
| Full-size style and edit replies | MarkdownLoan, md_bridge_open, md_bridge_direct, md_bridge_feed, md_bridge_step, md_bridge_copy, md_bridge_take | Same two files and optionally markdown_bridge.h for native C |

## Vendoring

From examples/exact3/markdown, run the following with a scratch target.

```sh
python3 shared/publish.py "$CARGO_TARGET_DIR/markdown-shared"
```

Copy both K files from the output directory as siblings. The command
copies [markdown.lsrk](shared/markdown.lsrk) unchanged and assembles
markdown_core.lsrk from the canonical parser, vendored text validation,
field functions and paged parser. This is a single copy of the core in
the consumer. It replaces the old concatenation of 22 Markdown files.
The script needs no Rust source. It also copies the optional
[C11 adapter](shared/markdown_bridge.h). A standalone build produces
the same siblings, bindings and library with `./check.sh build`.

## Direct K calls

[The import test](oracle/shared_import.lsrk) runs as a separate module.
Use only the names needed by your client and import the record directly.

```text
from "markdown.lsrk" import MarkdownRange, md_range_new, md_wire_style

pub record MarkdownRange:
    start: u32
    end: u32
```

The declaration shows the layout. Define it only in markdown.lsrk.
Endpoints are half-open UTF-16 code units. Construction preserves the
supplied order. The caret constructor sets both endpoints to its input.

```text
md_range_new(start, end: u32) -> MarkdownRange
md_range_caret(at: u32) -> MarkdownRange
md_wire_style(source: Slice[u8], selection: MarkdownRange, reveal: bool, edit w: Slice[u32]) -> u32
md_wire_payload(command, argument: u64) -> u64
md_wire_edit(source: Slice[u8], selection: MarkdownRange, command, argument: Slice[u8], edit payload: Slice[u8], edit w: Slice[u32]) -> u32
```

Use reveal=false for None. For an edit, pass the command name and
argument separately. md_wire_payload takes their byte lengths and gives
the required scratch size in bytes. For direct calls both lengths must
fit u32. K writes the counted name and argument into the scratch slice.
Give each mutable slice its own storage. A successful call returns 0 and
publishes UTF-8 JSON in words w[2] through w[0] exclusive, one byte per
word. Copy before reusing the loan. Status 1 asks for more space, 2
means invalid UTF-8 and 3 means an invalid request. Ignore all result
indices on failure. Invalid commands return the same JSON error as Rust.

## Native C bridge

In the directory with the two published modules, generate the C ABI.

```sh
"$LASER" build markdown.lsrk --target=native64 --release --lean \
  --emit-abi . --static-lib libwire.a
```

Include markdown_bridge.h beside the generated markdown.h and laser_rt.h
in a C11 translation unit and link libwire.a. The Apple target owns its
external exact_mac_markdown and exact_mac_markdown_free symbols. Their
bodies can forward to these two functions.

```c
char *markdown_mac(const char *source, size_t len, uint32_t start,
                   uint32_t end, const char *command, const char *argument);
void markdown_mac_free(char *json);
```

Source is a borrowed byte span, including any embedded zeroes. Command
and argument are borrowed C strings. Pass valid pointers through return.
All three fields must be valid UTF-8, including an ignored argument. Empty
command selects style, with UINT32_MAX in start denoting no selection.
Any nonempty command selects edit. A non-null response is a separate
NUL-terminated allocation. Free it exactly once with markdown_mac_free,
even if another response is still live. A null result means no transfer.
The provider returns null on invalid UTF-8, allocation failure, an ABI
error or an interior output NUL. The caller must pair allocation and
release in the same C runtime. The existing Rust CString release function
must never receive the C allocation.

## Full-size loan protocol

The [C client](shared/markdown_bridge.h) implements the complete protocol.
The host lends zeroed storage on request and frees unpublished storage on
failure. K owns all fields and edits of MarkdownLoan. Its fixed field order
is shown below. Use the generated C layout, including its alignment padding.

```text
phase, start, end, op, words, width, continuation, count, utf8: u32
source, command, argument, payload, lines, bank, offset, address, allocation: u64
```

Begin each request with fresh state. Supply actual byte lengths to
md_bridge_open and use UINT32_MAX for limit on native64. A smaller limit
exercises the same transitions. Each call returns the next action. The C
ABI status must also be zero. Stop on any failure and discard private data.

| Action | What to lend or do |
|---|---|
| 0 | Failure. Release scratch, pages and any private result |
| 1 | md_bridge_direct takes the three inputs, payload bytes and words u32s. On retry supply fresh words of the new size |
| 2, 4, 5 | md_bridge_feed takes count bytes at offset in the source, command or argument respectively, plus bank number bank |
| 3 | md_bridge_feed takes empty data and the requested bank. K writes the decimal command length and colon |
| 6 | md_bridge_step takes continuation u64 words and the requested bank. Keep them live across calls |
| 7, 8 | Allocate allocation bytes once, including the terminator. Pass md_bridge_copy a writable window at offset plus the direct workspace (7) or requested bank (8). Pass an empty slice for the unused source |
| 9 | md_bridge_take returns the allocation size and transfers the completed result once. Release all parser storage |
| 10 | Consumed. A second take returns zero |

Banks have width u64 words each. K selects a direct u32 loan or a
continuation over numbered pages of up to 1,048,576 words. A page can
be requested repeatedly and must retain writes. This route needs one
active bank at a time and has no fixed simultaneous bank count. The
interpreter can be slower than the direct parser. Available host memory
limits dense documents. The tests cross the u32 boundary in planning
and use small page widths to exercise the actual transitions.

Run `./check.sh shared` with RUST_TREE set to the pinned Exact3 checkout.
It compares the C client with both original Apple functions, checks
ownership under sanitizers and runs the imported tests on native, Pilot,
ASan/UBSan and Wasm32. [Evidence](shared/evidence.json) records the pins,
counts and hashes of the vendorable files.
