# Core plan catalogue

This group owns the six paths in [coverage.csv](coverage.csv). The interface
below includes private calls shared with other groups. It uses the frozen
[plan](../PLAN.md). The coverage file records delivery separately.

| Rust item | K interface | Owner |
|---|---|---|
| build.rs main, admission!, names, rows, unread, semantic_presence | cp_catalogue_admission, cp_catalogue_build_step, cp_catalogue_generate, cp_catalogue_diagnostic, schema tables, target selection and field rules | Catalogue owns immutable format 7 vocabulary and dispositions. The caller supplies build flags. |
| catalog::KERNEL_DIGEST, NODES, PROPS, STYLES, HEADING_LEVEL, KEYBOARDS, ROLES, STATES, FLAGS, VALUED, RANGE, PAGE_TABLES | CP_* schema data and cp_catalogue_* projections | Catalogue, for program lifetime |
| IMAGE_NODES, CATALOGUE | cp_catalogue_images, cp_catalogue_suffix | Catalogue, by target |
| catalog::name, qualified | cp_name, cp_catalogue_qualified | Borrowed sorted ids and inspection's temporary UTF-8 bytes |
| AdmissionHost::{Portable, UIKit, AppKit, AndroidCanvas}, CURRENT, uikit_viewport | host tags 0–3, cp_catalogue_current, cp_catalogue_uikit_viewport | Caller holds target and optional column |
| section_counts, header, features, module_features | cp_section_counts, cp_header, cp_features, cp_module_features | Plan lends row views. Inspection consumes ordered visits synchronously. |
| vocab::material, MATERIALS, Column, column_index, NodeType, Overflow, PropId, ScrollEdgeEffect, StyleId, WhiteSpace | kernel/schema vocabulary and metrics | Schema owns these re-exports. The alloc prelude is Rust-only syntax. |
| list_row_inset, f64_fract_is_zero, f64_round, f64_ceil | cp_list_row_inset, cp_f64_fract_is_zero, cp_f64_round, cp_f64_ceil | Pure, IEEE bit payloads |
| support::Lower::{Metadata, Literal, Property, ControlType, PlaceholderColour, Paint, Node, Style, Column}, Field, style, column, field | cp_catalogue_lower_* and core Field tags | Immutable lowering, copied to caller |
| SUPPORT, LIST_SUPPORT, MUTATION_WORK, CARRIED, GUARD_CALLS, VISIBILITY_ID, VISIBILITY_KEY, ROOT_FONT_COMMAND, ROOT_FONT_KEY | CP_* and cp_catalogue_* tables | Catalogue |
| UNREAD, UNREAD_ROWS, PLAIN_TEXT_NONE, unread::*, unread_key, unread_style, unread_row | CP_* masks, cp_unread_key, cp_catalogue_unread_style, cp_catalogue_unread_row | Catalogue, filtered by caller mask |
| keys, native_reader, native_reader_for, carried, named, rotation, lookup_for, lookup | cp_catalogue_* and cp_lookup_for | Catalogue, inspection borrows results |
| terminal::style, lookup, surface_fields_ok | cp_catalogue_terminal_style, cp_catalogue_terminal_lookup, cp_catalogue_surface_fields_ok | Inspection requests projection, data link returns completion |
| Links::controls_support, supports | cp_catalogue_controls_support, cp_supports | Caller lends capabilities. Catalogue selects opcode or lookup dispatch and consumes reply. |
| Sources::new, kind | cp_sources_new, cp_sources_kind | Inspection owns classifications until scan end, plan retains original names |

The benchmark workload is a pass over mixed binary64 exponents and signs
through the integer predicate. Compare paired elapsed nanoseconds for the
same inputs and checked count, alternating first runner after warmup.
Record storage and process memory. Shipping Rust remains the baseline.

## Build and evidence

Use the shared Exact3 environment with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. Set RUST_TREE to the unmodified
Exact3 checkout and provide the pinned rustc, Cargo, Python 3, Node, kmutate
and compiler/Exact3 pin variables. Run inside this directory or name its
check.sh from another directory. Outputs below CARGO_TARGET_DIR/cp_catalogue
are disposable. Allow room for a separate Cargo target and a copy of the
Rust source tree.

| Command | Work |
|---|---|
| `./check.sh build` | Check the import and build the joined static library with Lean. No Rust checkout required. |
| `./check.sh regenerate` | Rebuild the runtime admission cache in CARGO_TARGET_DIR/cp_catalogue/schema.lsrk without a Rust tree. |
| `./check.sh replay` | Also replay committed answers in laser test and on wasm32. No Rust checkout required. |
| `./check.sh harvest` | Write the unmodified Rust answers to stdout. This does not update the checked-in vectors. |
| `./check.sh differential` | Re-harvest, require identical vectors and run replay, kmutate and entry bypass checks. |
| `./check.sh integrated` | Re-harvest, replay and run the stock and adapted suites. |
| `./check.sh` | Run both branches of the gate and write evidence.json, including failed integration. |
| `./check.sh bench` | Print the optimized integer-predicate samples and combined process high-water mark. |

Each mode checks the vendored sources against the newest published
base snapshot. Keep the checkout layout including base/snapshot.
Set K_PIN to the commit of LASER. The runner checks it against the
binary's Git checkout where present and records the executable hash.
For an installed tool the environment supplies the commit. The Wasm
linker is located on PATH or in the active rustc sysroot.

The full gate requires zero Cargo failures, equal test outcomes and
byte-identical candidate ledgers. The reference census currently fails.
The checks preserve that failure. No tests, flags, ledgers or source files
in the reference checkout are changed.

## Admission compiler

The input lists in rules.lsrk represent the typed arguments to the
Rust macro. They include the lowered pairs in declaration order,
refusals, reader bits, explicit constructs, lists, guards, mutation
work and the kernel property kinds. They contain no derived support
table, carried map or hash index. The development tool oracle/rules.py
reprints the literals, resolving enum constants against the Rust
source. The gate requires those inputs to match the committed K.
A build, regeneration and replay need only the committed files.

cp_catalogue_admission takes a target mask and mutable metadata and
text buffers. It expands the lists over ordinal-sorted kernel names,
uses the schema SVG specification and the paint field lookup, filters
each target, assigns unread bits and computes the lookup slots. It
publishes the same five-word descriptor format as the schema compiler.
Group 19 holds property id and carried kind, 20 property id and reader
bit, 21 the special names. Status 1 requests more space, 2 rejects
a target and 3 reports a full hash index. Discard output on failure.

For the cache the host packs the K results for mask 11, the union of
the pinned rows, alongside the other immutable vocabulary. Only the
independent groups in schema.lsrk are inputs. The gate compares the
entire regenerated file byte for byte. For the Rust consumers the
adapter compiles the requested mask directly. The matrix checks the
cache against the fresh rows and all fourteen ordered tables against
the original build, including payloads, reader bits and carried kinds.

## Schema compiler

The build tool uses generator.lsrk and the JSON reader from base 006.
The standalone join includes it. The lead's runtime join uses only the
published tables and the functions in join.txt. A K build and replay need
no Rust sources. With RUST_TREE set, the adapter passes the two original
files to this compiler and uses its generated output for the Rust build.

Start cp_catalogue_build_step at stage 0 with reply 0. Request 1 reads
plan/tables/format.json, request 2 reads scene/tables/scene.json and
request 3 publishes the two successful results. Resume with the request
id and completion status. Zero after publication means done. Any failed
request returns 0xffffffff. Discard both unpublished tables on failure.
Cargo owns file handles, environment access and output paths.

For requests 1 and 2, cp_catalogue_generate consumes the raw bytes and
flags. Lend scratch for the token tree, decoded UTF-8 pool, metadata
and output text. Four words per input byte plus eight and one pool
byte per input byte suffice for parsing. Output storage is retryable.
The metadata starts with two counts (rows, bytes). Each row uses
five u32s (group, offset, length, value, auxiliary). The group ids in
schema.lsrk also apply here. Groups 16 and 17 carry heading bounds
and the valued-state bit. If the heading is not a pair of u32
literals, group 18 carries its JSON spelling for the declaration. Rust
type checking then decides if that initializer is legal. Section rows carry an ordinal and pagination
flag. Feature rows carry a selector and source table id. Selectors
1 through 9 mean present, enum name, decimal wait, non-GET, graphql,
gate alias, key alias, boolean and option. See generator.lsrk for the
failure codes and oracle/adapter/constants.rs for the host protocol.

On refusal cp_catalogue_diagnostic writes the public cause or returns
0xffffffff for short output or an unknown status. Status 5 takes the
offending codec from the pool using the two metadata words as offset
and length. JSON failures leave the byte cursor in tree[0]. The
original build's private panic locations and Rust stack trace remain
host details.

The stock Rust adapter consumes Rust declarations, so its shim prints
the resulting constants in Rust syntax. K computes the entries and
their ordering. The adapter passes the original plan and scene JSON
bytes without a serde derive. This build targets format version 7,
the pinned kernel ids and admission vocabulary. A different schema
can produce different descriptors. Adding a new Rust Plan field or
changing its type still requires the corresponding consumer binding.
The runtime's optimized field masks target the pinned Plan layout.

## Representation and calls

* The frozen schema defines CpAdmissionHost and CpLower. Standalone check
  copies types.lsrk beside catalog.lsrk. The joined graph uses one copy of
  the types and follows join.txt. The embedded schema.lsrk is input data at
  the Exact3 pin. There is no Rust extraction step in a K build. The tables
  preserve wire order and group boundaries. A descriptor holds the u16
  byte offset, u8 count, reserved byte and u32 payload in little endian.
  cp_catalogue_count counts raw rows. Pass a raw offset to cp_catalogue_row
  and cp_catalogue_word. An excluded row returns 0xffffffff. Use the same
  raw offsets after filtering. The seven target bits from low to high are
  native, scene admission, canvas field events, canvas images, vectors,
  vector images and core no_std.
* cp_name returns an index into a sorted u16 domain carried as u32, with
  0xffffffff for absence. cp_catalogue_qualified writes into the scan
  buffer and returns its length, -1 for space and -2 for malformed UTF-8.
  The caller provides temporary capacity. Catalogue retains no loans.
* Lowering packs the tag in the low byte, then a 16-bit id and a high byte
  for column kind. Schema properties carry a packed Field above the tag.
  For caller-created Property values pass the full u32 Field directly to
  cp_catalogue_lower_property. This preserves even a border's high bit.
  cp_catalogue_named returns a raw SUPPORT offset. cp_catalogue_key scans
  SUPPORT then UNREAD, resuming at the last returned offset plus one.
  Absent results use 0xffffffff. Boolean accessors reject invalid tags.
* cp_section_counts accepts the 63 plan lengths in CP_SECTIONS order.
  cp_header and cp_module_features take their fields in schema order and
  return selection masks relative to CP_HEADERS and CP_FEATURES[60..].
  cp_features takes one table id, the relevant fields in that row, and
  the fetch method and body slices. Lengths and optional-presence flags
  stand in for variable data. Its mask indexes CP_FEATURES. Drain set bits
  low to high before advancing to the next row. All ones means invalid.
  The adapter projects Plan fields and transports enum names owned by
  exact-plan. K decides presence, aliases, defaults and timer wait digits.
* cp_catalogue_request returns 0 for invalid text, 1 for full-key lookup,
  2 for opcode dispatch on the suffix after `opcode.`. Supply the one
  response to cp_supports. Links bits 0 through 4 are DATA, viewport,
  terminal projection, host facts and accounts. For a terminal resource,
  pass reply 0 to cp_catalogue_surface_fields_ok. Only result 2 asks for
  the linked projector with its default sample. Resume with reply 1 for
  no projection or 2 for success. Results 0 and 1 reject and admit.
* The inspection scan lends a UTF-8 pool, five u32 words per source and
  one mutable byte per classification. Supply fetches first, then
  modules. The five words are name start and size, package start and
  size, and tag 0 (fetch), 1 (module) or 2 (live). cp_sources_new checks
  every span before writing. It returns 0, 1 (malformed) or 2 (short
  output). Pass the initialized prefix with the unchanged rows and text
  to cp_sources_kind. Result 0 borrows the query itself, 8 through 11
  index CP_SPECIAL, and 0xffffffff rejects malformed inputs. Release
  the scan storage after inspection.

## Scope and scaffolding

There are 1,141 K lines in the group root, including the immutable
tables, plus unmodified vendor inputs. The runner and top-level oracle
have 2,722 lines including benchmark and replay. The adapter directory
has 805 Rust lines and 124 Python lines. Counts exclude vectors, generated bindings
and scratch code. None of the scaffolding earns coverage.

NaN outputs compare by class. Other float results compare by bits,
including signed zeros. The full check also runs a seeded comparison
on a million documents per schema and a million text cases spanning
name lookup, support, dispatch, feature visits and source classification.

The adapter only runs in the native std
configuration here. It passes Cargo cfg values to K and renders constant
declarations for existing Rust consumers. It borrows or copies Rust
values into the ABI, retains temporary storage, dispatches requests and
delivers visitor calls. Rust provides the other groups, external types,
schema re-exports, real linked callbacks and the original tests. The
standalone Rust oracle uses private modules by path and an instrumented
capability record for the private links call. See research.md for limits.
