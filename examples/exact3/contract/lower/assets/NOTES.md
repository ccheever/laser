# Assembly

Use `base.txt` and `sources.txt` in the lead join. The group uses
`cl_text`, `cl_put`, `cl_same` and `cl_decimal` from foundation. Its
standalone build reads foundation/bytes once. Plan semantics sources,
number UTF-8 and style words now resolve to the shared vendor files.
The eleven base modules agree byte for byte with snapshot 007.
The earlier parent-manifest and duplicate-ledger findings are resolved.
The group writes only its own coverage rows.

The group now consumes `shared/occurrences.lsrk` for bundled, profile,
image and font visits. `shared/theme.lsrk` uses `vendor/forma/types.lsrk`.
The standalone join applies the same private visibility to shared
functions as the lead join. A visit arena is local to the call. A
profile or image cursor carries the generation across pages. K owns
the shared visitor stack in `cl_assets_sources` and the transient hash chains
in `cl_icons_kept`. Their callers lend only input and result arrays.

## For the lead

**Sounds.** File field 4 and every path and authored source now
come from cs_file_declaration, cs_ast_text and cs_ast_span. File reads
and hash/parser windows already use u64 offsets. Please expose a paged
text and declaration lease with u64 IDs so the duplicate index can
revisit an earlier path across windows. Neither the current CsFile
row count nor a packed table of path bytes can exceed u32.

**Bundled media.** The published CsFile visitor reads a component
view, positions, attributes and nested templates. The checker receives
an already inlined view. The watcher still needs the syntax provider's
inline operation on a whole file, with expansion failure yielding an
empty view. Please supply its output lease and the original span IDs,
including repeated expansions. Packed syntax and SVG provider windows
remain u32.

**Fonts at 03cc742837, compiler 3214567e.** The adapter supplies a
document, measures, plan stack IDs and upper-weight/italic pairs.
K now indexes syntax uses and visits, resolves let bindings and looks up
the selected CSS slots and faces in the published stores. Each lookup
still starts from an immutable Rust owner. Please expose a retained
generation for LowerCx and Lowerer with stack insertion, clear and
invalidation on plan changes, plus interned CSS IDs and the scale
expansion provider. Rebuilding a first-spelling store can be quadratic.
The aggregate also needs a mutable expression owner for applying family
edits across calls. The syntax crate keeps Span's expression ID private,
so the bridge publishes the original span by handle. Files and tables
still need the wide leases described below.

The earlier aggregate color-copy conflict has cleared. The parent
assembler joined 557 inputs at 03cc742837. For images, a syntax loan
contains up to 64 expanded expression rows and holes for pending children.
K returns requests for value arms only, in authored order. The Rust syntax
provider retains handles between calls. A profile or tag loan holds at
most 128 attributes, with ordinals carried outside the loan.

The local synchronous ABI supplies zero-filled u32 slots with room for
twice the count plus one at these boundaries.

* `cl_assets_visit` retains the table throughout one ordered visit list.
* `cl_assets_sound_step` retains it from the first source through completion.
* `cl_icons_declare` retains it while forms are appended. After all
  declarations `cl_assets_icon_commit` clears and reuses that storage for
  the resolved names. Discard unpublished output on failure.

The sfnt reader takes a u64 logical file length and a flag for an already
selected table. Result 5 requests another loan at the offset and size in
the first two words. At `cl_assets_font_step` the corresponding command is
15 and the range is in words 5 and 6 of the face. The confined-read byte
count was already u64. None of these changes modifies shared records.

For `cl_assets_sound_step` pass the logical file length and a zeroed
15-word u64 state per source. Status 10 requests a loan starting at
`state[0]`. A nonfinal loan of 64 KiB works for parser and hash stages.
Use a fresh state for the next source. `cl_sounds_parse` alone needs
six words. The private scratch arrays for small SVGs require no loan.
On retry use the size in `meta[0]` for each of the six buffers.

Two issues remain for a full K job.

1. Give the lowering generation ownership of the icon name, SF name,
   refused, used and font stack indexes. The enclosing stores must
   invalidate or update the indexes at declaration, replacement, clear
   and generation change. Keep the first match for duplicates, including
   the original map iteration order on case-insensitive family lookup.
   In the interim Rust projects the enclosing stores on each query.
2. Provide leases for paged text, rows and output from the syntax and
   file providers with u64 logical offsets and u32 window sizes. The
   current ABI cannot represent an arbitrarily large Rust string or a
   packed collection as one slice. The group retains checked conversions
   and records this as a gap in its ledger.

See [the audit response](AUDIT-RESPONSE.md) for checks and limitations.
