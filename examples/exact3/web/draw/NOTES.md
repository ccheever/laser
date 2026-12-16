## For the lead

Shared declarations need no edits. Join sources in [order](order) and
stage the frozen types and base 006 imports. The draw entry consumes
checked Contract calls. The bridge in oracle/adapter/wire.rs shows the
SurfaceType tags, u32 little-endian lengths, field names and enum words.
Preserve field order. The layout result uses three u32 cells for status,
fixed byte size and writer set. The module reader needs prior general
Wasm validation. See research.md for the evidence boundary.

Stage ignore.lsrk from base 006 alongside the earlier imports for the
signature visitor. web_draw_select_calls now takes all surface calls plus
a framed name table. The three entry signatures in PLAN.md are unchanged.
The file job cannot publish payloads above one u32 slice. A future
chunked protocol must keep the original input available to provenance,
the module reader and the asset publisher until the publication commits.

For the audit revision, web_draw_children accepts a u64 site like
web_draw_scope. web_draw_path takes two byte slices of length-prefixed
resolved components (app, file). Supply its result, 0 or 2, as the
containment flags in the resolve completion. Rust still supplies the
components, provenance key and I/O. Malformed module signature messages
can differ from serde_json. See AUDIT-RESPONSE.md and repro/README.md.

### Seams, 2026-12-16 (STEER v2)

Adopted json-value and publication-files for drawing.rs (commit
de6e57aa3f). The adapter now hands K `serde_json::to_vec` of the
manifest Value and the flat lists of shared/adapter/file_map.rs. K reads
the manifest keys and rows (manifest.lsrk, base_pull) and inserts into
`inputs` and `assets` through shared/file_map.lsrk (publish.lsrk,
imported, not copied). No row becomes complete. Requests:

- plan-view: plan_view.lsrk has no surfaces table. drawing.rs reads
  `node.surface` and, per surface, `name` (a string id) and `args` (an
  expression list). It also reads the surface argument expressions
  (`codes` emits them as Code). Please add a surface word to the nodes
  table, a surfaces table (name string, argument start and count) and
  the argument code pool. `on_route` also calls regions::selection and
  regions::included, which belong to the regions group, and
  `any_surface` and `can_share_data` read the worlds, motion, media and
  modules facts (census-maps).
- json-value for drawing_layout.rs: the Rust uses serde only for the
  Layout signature (`from_slice` and `to_string`), and that work is
  already in K (signature.lsrk reads with base_pull and writes the
  descriptor). Nothing more is needed from the seam. The row stays
  partial on contract-session (Contract compiler, SourceMap).
- drawing.rs also waits on host-io (resolve and read; the K file job
  already requests them), on provenance::key (the provenance group's)
  and on wasm-parse (the adapter runs wasmparser's validate_all before
  K's module reader). drawing_module.rs waits on wasm-parse only.
- draw now imports shared/file_map.lsrk (publish.lsrk), so the joined
  build needs it staged for draw (LEAD-NOTES of 7602c1a53b says no group
  imported it yet).
- Compiler parity, found while checking a sweep survivor (not changed
  here; the compiler is outside this lane): writing an arena element
  past its length traps on the pilot arm but not on the two native arms.
  `var buf: Arena[u8]=arena_new(2)`, two pushes, then `buf[3]=5` gives
  `pilot=Err(Trap(Bounds { detail: "arena.set(3) out of bounds (len=2)" }))`
  and returns normally on native -O3 and on ASan/UBSan. Reproducer:
  $LANE_ROOT/scratch/oob/oob.lsrk (`laser test oob.lsrk`), compiler
  3214567e. No draw input reaches such a write; draw's back-patch
  (signature.lsrk web_draw_set32) writes only inside bytes it pushed.
