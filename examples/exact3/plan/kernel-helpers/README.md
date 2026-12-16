# exact-plan-kernel-helpers

Experimental port at Exact3 fa6a2bcc. Five modules have a K implementation
of their helper logic. The bridge and decoration modules still need
kernel style services. See coverage.csv for per-file status.

## Interface and ownership

Function names omit the kh_ prefix. Constants use KH_. Plain Rust
fields, discriminants and ordered arrays travel in declaration order
unless the plan wire defines an ordinal.

| Rust module and public surface | K counterpart | State and publication |
| --- | --- | --- |
| lib · bound_prop, wakelock_bound, panel_sites | bound_prop, wakelock_bound, panel_sites | K walks borrowed plan bindings and parent ranges and publishes ordered node IDs. |
| activation · REPLAYED, WOKEN, WAITS | REPLAYED, WOKEN, WAITS | K ROM contains event ordinals and source names. |
| activation · wake, runtime_kept, offers_tools | wake, runtime_kept, offers_tools | K reads plan resources, media, code and tool descriptions. Caller takes optional query list or flags. |
| bridge · RuntimeFonts, intern, names, interned, truncate | rows and name bytes, intern, interned, truncate | K allocates IDs and byte spans. Rust mirrors published names to return a String slice. Truncation retires both views. |
| bridge · RuntimeFamilyMember (name, quoted), runtime_family_members | member spans, runtime_family_members | K validates the list before publishing borrowed names. |
| bridge · BridgeError (UnknownProp, UnknownStyle, PropKind, Unset, Style, StyleKind, FontStack) | prop_value and set_style status words and payload | K returns tags. The adapter retains the offending typed input and dynamic setter diagnostic. |
| bridge · icon_of, icon_source, atom_face_paint, prop_value | icon_of, icon_source, atom_face_paint, prop_value | K reads strings and icons and publishes spans or wire text, ordered refusals and typed prop result. Scoped colors remain incomplete. |
| bridge · unsets, set_style, set_plan_style, set_binding_style, set_runtime_font_style | unsets, set_style, set_plan_style, written | K reads schema flags and metrics, selects values and updates authored bits. The host lends the column and applies dynamic patches and scope guards. |
| bridge · window_with, pinned, tuples, set_tuple, tuple | window_with (pairs or text), tuples, set_tuple, tuple | K temporary digits and per-session tuple. Return previous tuple on replace. Adapter holds the thread slot. |
| bridge · edit_token, theme_table, theme_table_at | edit_token, theme_cache, theme_entry | K owns journal contents, invalidation, tuple hits and entry projection. Host pins buffers and caches opaque kernel handles. |
| bridge · set_role_overrides, role_overrides, role_colour | role_id, role_colour, edit_token | K resolves portable role values. The host constructs and installs the kernel table and owns its lifetime. |
| bridge · names_font_token, family_binding, inherited_varying, plan_stack | names_font_token, family_binding, inherited_varying, plan_stack | Borrowed token and family rows. Only the session interns new names. |
| bridge · KeyframesTable, KeyframesLink, keyframes, resolve | rule bytes, state tags, optional link, keyframes, parse_frames, resolve | K uses the vendored Motion grammar and caches success and failure. Rust projects cells into typed rules and mutates the typed animation vector. |
| decorations · StyleTable, decode, get, names | style_table, style_get, ordered tape links | K issues one ordered write per row, accepts the setter result and stops on the first failure. Rust pins the tape and calls the kernel setter. |
| decorations · decode, encode, from_value, ATOM_FACE_FIELDS, atom_faces, face_color | decode, encode, from_value, ATOM_FACE_FIELDS, atom_faces, face_color | K owns offset conversion, validation, portable colors and JSON. The kernel supplies scoped theme values and interns extended colors. |
| design · Token (name, value, slices), Edit (structure, base, design, tokens, scrub), Scrub (id, rev, run), older | length-prefixed token and edit records, older | Caller lends snapshots. K compares run and revision, including retired runs. |
| design · structure, shape, tokens, digest | structure, shape, tokens, digest | K remaps strings and pooled code in the standard plan encoding, projects the shape and computes SHA-256. |
| design · batch, notice, snapshot, Edit::json, Edit::parse | batch (modes 0, 2, 1), edit_json, edit_parse | K assembles only compatible edits and owns JSON conversion. Scrub mark is optional. |
| head · ViewId, HeadNode, Children (Slice, Owned), ids, owned, iter | u32, node record, ordered children range | Rust constructors and slice projections preserve storage lifetimes. K requests node, parent and host block data in traversal order. |
| head · Head (title, description, image, canonical, robots, status, edited), fields, inactive_of, head_of, tab_panels | field slots, field, walk (modes 1, 0, 2) | K owns traversal, selection, depth and ties. Host appends one reply to the tape per request. Caller takes selected fields or ordered IDs. |
| uses · Capability (all 37 variants), ALL, name, from_name | u32 ordinal, name table, name, from_name | K immutable bit-order names. Adapter pins static string results. |
| uses · Uses, NONE, with, has, with_grants, beyond, is_empty, iter, Display::fmt | u64, zero, with_cap, has, with_grants, beyond, is_empty, next, display | Caller owns value. K parses grants and writes names in bit order. |
| uses · Units, uses, uses_units, svg_islands, svg_filters, runs_sounds, uses_midi, uses_picture_in_picture, keeps_midi, chooses_locale | borrowed unit ranges, uses, uses_units, high bits 46, 45, 40, 41, 43, 42, 44 | K scans plan and unit rows. Additional code extends the plan's result. |

## Calling contract

Plans and packed typed values are trusted loans from a validated Exact3
object. The packing contract is in oracle/adapter/pack.rs and analysis.rs.
Byte strings carry a little-endian u32 length. The common directory has
an offset and row count per table. Portable indices are u32, revisions
and byte accounting u64. Public text inputs are UTF-8. Invalid wire
shapes supplied directly to internal routines can trap. The caller must
discard unpublished results after a trap. The charge is then unknown.

The caller supplies exclusive storage for each invocation. K chooses
the used prefix and publishes a length or status. KH_NO is the all-ones
u32 sentinel for a missing reference or insufficient space, according
to the operation. Read each operation's status before consuming output.
High words carry diagnostics, flags, request kinds or counts. For a walk,
the adapter appends one reply to the tape and resubmits it, growing a
short tape or scratch buffer when asked. Earlier callbacks are never
called again. The walk saves its step in dst[16..32] (a check word with
the mode, the scratch width, the tape position and the loop state), and
a resubmission resumes there, so a walk reads each reply once. A new
walk passes a zeroed dst; with fewer than 32 words it starts over. Font and theme
owners keep their published prefixes between calls and release storage
when the session ends. The production library has no Rust build step.
oracle/source.py joins K sources and their reachable vendor definitions.

## Reproduce

Source the port environment. It sets LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN.
Set RUST_TREE to the pristine workspace if it differs from EXACT3_BASE.
A lane uses its own Rust copy. Use the pinned offline registry and Node.
Run from this directory.

```sh
./check.sh
./check.sh bench
./check.sh k-only
```

The check regenerates the Rust answers in a private workspace, compares
the committed TSV, builds the K static library with Lean, runs laser test,
refuses individual faults, and runs the Wasm tests in Node. It installs
the ABI adapter in a separate workspace for Cargo tests and the same
vector program. The original nine inline tests stay byte-for-byte intact.
There are no separate Rust test files. The benchmark alternates two
optimized implementations of the mixed-grant workload. It counts heap
requests seen by Rust's allocator. These samples do not measure peak RSS.

The native audit replaces each generated call used by the adapter with
an early return in a disposable build. Each change must alter the stock
vector output or fail a Rust assertion. A second release example links
both the unmodified crate and the adapter to compare generated inputs
without separate-process serialization. Its fixed seed and input appear
in the first failed comparison. Public text APIs take UTF-8. A separate
raw byte test checks acceptance against serde_json before that boundary.

`./check.sh k-only` needs no Rust tree. It builds the K library with
Lean, replays the committed oracle/vectors.tsv and the private tests on
three arms, refuses every row of oracle/mutations.tsv and runs the same
suite as Wasm in Node. Regenerating the Rust results, the Debug table,
the adapter's Cargo tests, the generated comparisons and the scaling
test need the full check.
The Rust Debug escape table is regenerated with the selected rustc and
compared across the full non-ASCII scalar range. Floating prop results
compare NaNs by class and other values by bits, including signed zeros.

The two K programs in repro/ are also tested with the main library.
They isolate the generated kernel setter needed by both partial modules.
The adapter supplies typed style patches, scoped tables and extended
color interning. It forwards the actual kernel results to K. The
request includes a paint cursor so a resumed write never revisits an
earlier field. Host memory, huge plans and nondefault Motion links are
outside the demonstrated coverage. See BLOCKERS.md for the line ranges.

The Rust harness, adapter and check programs are scaffolding and excluded
from ported lines. The adapter preserves ordinary run-time calls. The
Rust const qualification of name and bitset helpers is lost at the FFI
boundary. A caller relying on const evaluation needs a separate solution.

To reproduce the automatic mutation sample, run this from the crate.
Each unchanged copy must pass first. The probe joins the copy's K and
replays every committed vector group that reaches the mutated file,
with the private tests. mutation-results.tsv holds the last full run
(532 faults over the 23 files). Thirteen files ran under compiler
91ed8193. wake, writer, json and schema ran under 335a4d45, as did a
second sweep of activation, decorations, design, head and paint after
they changed; uses ran while the binary changed. Each of the 66 faults
the run accepted
now has a vector or test, recorded as a row of oracle/mutations.tsv
that the check must refuse, or a line in mutation-survivors.tsv giving
why the changed program is the same program. One, debug.lsrk 22
(`cp==KH_NO` to `false`), makes kh_debug loop on an invalid byte; kmutate
counts a hang as refused, and it has no row because it would hang the
check.

```sh
for f in *.lsrk; do
  [ "$f" = probe.lsrk ] && continue
  kmutate "$f" --root . --max 25 --seed 7 --jobs 2 --run "python3 oracle/probe.py $f"
done
```

The vendored base files are snapshot 006. check.sh first runs
../../base/refresh.py on vendor/base, which fails on a stale copy. The
colour tie constant differs between x86-64 and AArch64, so
oracle/source.py joins the file for the host, as svg-parse/join.sh
does. The schema ID constants, plan table layout, role aliases and
Unicode Debug ranges are committed K, so no Rust input is needed to
assemble or build the K library (`./check.sh k-only`).

## Size of the scaffolding

Rust fixture generation, generated comparisons, Unicode verification
and benchmarks total 3,260 lines. The adapter totals 1,870 lines,
including 164 copied unchanged from plan/analysis. Python scripts total
996 lines, the Node runner 11, comparison K under oracle 363 and the two
K reproducers 18. These counts exclude vector and mutation data,
generated bindings, the shell entry point and vendor. The 23 top-level
K fragments total 3,201 lines. Coverage counts the source lines of the
seven original Rust files.
