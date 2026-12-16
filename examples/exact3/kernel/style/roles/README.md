# Roles and platform colors

Run ./check.sh in this directory in the parent environment.
See [the ABI](NOTES.md) and [the public inventory](../README.md).
For a focused mutation pass, run the following from the parent for
each source in SOURCES.txt.

```
kmutate roles/role.lsrk --root . --run 'python3 -B roles/oracle/run.py'
```

K owns name lookup and the variable exceptions, fallback selection,
theme property spelling, validation of native assets and selectors,
literal scanning, platform parsing and serialization, intern capacity,
report merging and change detection, override table edits, two-hop
lookups and generation arithmetic. The schema ROM supplies the original
names, aliases, platform bindings and two RGBA pairs. A session edit
replaces only the first matching entry. Unknown ids and self references
are removed after applying the complete edit batch.

Rust stores and synchronizes the platform and report maps and compares
canonical strings to find a previous platform slot. It owns the atomic
counters, TLS and scope restoration, Rc and Weak registrations, retained
wide payloads, reference and theme CSS composition, accent substitution,
public references, diagnostics and the final concrete fallback dispatch.
Both Rust files have partial coverage.

The fixed oracle compares bytes and ranges, both fallback columns,
table order and publication after each update. The generated oracle
uses one million inputs each for role, native name, platform parser,
literal scanner, CSS system and web accent classifications and property
spelling. It captures the unchanged scanner's calls separately from
the end-to-end test that checks actual interned colors. The comparison
includes invalid bytes, Unicode spaces and 8,192 nested parentheses.
The Rust example, helper and generated comparison occupy 669 lines
and the adapter 150. Neither count contributes to K coverage.

## Interface and ownership plan

The shared names below describe the public API. The focused ABI also
retains the short entry points in NOTES.md for existing consumers.
The registry owns immutable platform entries and the report generation.
A session owns its ordered keys, packed color columns and wide keep.
The per-thread context owns installation order, binding, accent and
property visibility. The caller supplies exclusive storage and transports
thread-local and synchronized operations. K chooses the transitions and
the prefix to commit. CSS calls own their cursors and borrow their inputs.

| Rust module | Rust items | K counterparts | Authority |
|---|---|---|---|
| style/roles | `session::{bind, bound, generation, install, installed, overrides, set_overrides, Installed, Roles, RolesScope}` | alias of defining row | provider |
| style/roles | `Column` (`Apple`, `Neutral`) | `u32 tag` | role session |
| style/roles | `PlatformColor` (`ios`, `macos`, `web`, `fallback`, `text`) | `KsPlatformColor` | role session |
| style/roles | `LiveProperties` | `KsEntryRef` | role session |
| style/roles | `AccentScope` | `KsAccentScope` | role session |
| style/roles | `role`, `role_of`, `is_known_reference`, `is_css_system`, `set_column` | `ks_style_roles_role`, `ks_style_roles_role_of`, `ks_style_roles_is_known_reference`, `ks_style_roles_is_css_system`, `ks_style_roles_set_column` | role session |
| style/roles | `column`, `role_pair`, `role_fallback`, `reported`, `reported_generation` | `ks_style_roles_column`, `ks_style_roles_role_pair`, `ks_style_roles_role_fallback`, `ks_style_roles_reported`, `ks_style_roles_reported_generation` | role session |
| style/roles | `follows_accent`, `web_accent`, `is_tint_role`, `set_reported`, `references` | `ks_style_roles_follows_accent`, `ks_style_roles_web_accent`, `ks_style_roles_is_tint_role`, `ks_style_roles_set_reported`, `ks_style_roles_references` | role session |
| style/roles | `theme_css`, `SCHEME_COLOR`, `scheme_classes`, `theme_property`, `live_properties` | `ks_style_roles_theme_css`, `KS_STYLE_ROLES_SCHEME_COLOR`, `ks_style_roles_scheme_classes`, `ks_style_roles_theme_property`, `ks_style_roles_live_properties` | role session |
| style/roles | `scheme_color`, `overridden_canvas_text`, `tint`, `authored_accent`, `scoped_accent` | `ks_style_roles_scheme_color`, `ks_style_roles_overridden_canvas_text`, `ks_style_roles_tint`, `ks_style_roles_authored_accent`, `ks_style_roles_scoped_accent` | role session |
| style/roles | `accented`, `painted_accent`, `painted_override`, `accent`, `overridden` | `ks_style_roles_accented`, `ks_style_roles_painted_accent`, `ks_style_roles_painted_override`, `ks_style_roles_accent`, `ks_style_roles_overridden` | role session |
| style/roles | `platform`, `native_name_ok`, `intern_literals`, `parse_platform`, `reference_css` | `ks_style_roles_platform`, `ks_style_roles_native_name_ok`, `ks_style_roles_intern_literals`, `ks_style_roles_parse_platform`, `ks_style_roles_reference_css` | role session |
| style/roles | `ColorValue::themed`, `ColorValue::fallback`, `ColorValue::system_name` | `ks_color_value_themed`, `ks_color_value_fallback`, `ks_color_value_system_name` | role session |
| style/roles/session | `Roles` | `KsRoles` | role session |
| style/roles/session | `RolesScope` | `KsRolesScope` | role session |
| style/roles/session | `Installed` | `KsInstalled` | role session |
| style/roles/session | `Roles::new`, `Roles::overrides`, `Roles::generation`, `Roles::set` | `ks_roles_new`, `ks_roles_overrides`, `ks_roles_generation`, `ks_roles_set` | role session |
| style/roles/session | `bound`, `installed`, `bind`, `install`, `overrides` | `ks_style_roles_session_bound`, `ks_style_roles_session_installed`, `ks_style_roles_session_bind`, `ks_style_roles_session_install`, `ks_style_roles_session_overrides` | role session |
| style/roles/session | `generation`, `set_overrides` | `ks_style_roles_session_generation`, `ks_style_roles_session_set_overrides` | role session |
| style/roles/session | `Installed::new`, `Installed::roles`, `Installed::install`, `Installed::uninstall` | `ks_installed_new`, `ks_installed_roles`, `ks_installed_install`, `ks_installed_uninstall` | role session |
| style/roles | LiveProperties::drop, AccentScope::drop | ks_style_roles_live_properties, ks_style_roles_authored_accent (restore) | thread |
| style/roles/session | RolesScope::drop, Installed::drop | ks_style_roles_session_bind (restore), ks_installed_uninstall | thread |
| style/roles/session | Roles::default | zero KsRoles with no keep | session |

The coverage ledger records which parts have passed through K. No
claim about the rest of the style crate follows from this group.
