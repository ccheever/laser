# Core plan catalogue

This group owns the six paths in [coverage.csv](coverage.csv). The interface
below includes private calls shared with other groups. It uses the frozen
[plan](../PLAN.md). The coverage file records delivery separately.

| Rust item | K interface | Owner |
|---|---|---|
| build.rs main, admission!, names, rows, unread, semantic_presence | cp_catalogue_* schema tables, target selection and field rules | Catalogue owns immutable format 7 vocabulary and dispositions. The caller supplies build flags. |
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
