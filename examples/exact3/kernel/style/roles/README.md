# Roles and platform colors

Run `./check.sh` with the environment in the [style README](../README.md).
It builds a focused closure of the shared providers and the files in
[SOURCES.txt](SOURCES.txt). The stock example must reproduce [the fixed
vectors](oracle/vectors.txt). K must agree on the three Laser arms and
in Node on Wasm. A second disposable workspace replaces only the roles
bodies and runs the original style and exact-svg-file tests. The
[results](evidence.json) cover these two files. The lead checks the
joined crate.

`./check.sh build` needs no Rust sources. `./check.sh bench` writes
[paired samples](baseline.json). Regenerate vectors deliberately with
`./check.sh harvest` after reviewing the reference. The normal check
compares without updating them. Native libraries, Wasm and overlays
go under `$CARGO_TARGET_DIR/roles`.

The [call contract](NOTES.md) describes the buffer layouts. The lead's
[interface inventory](../README.md) gives the planned shared names.
The tables below give the actual entry points including short names used
by existing clients. Each key in a session or report addresses the same
index in the shared color table. A request to acquire the new wide set
precedes a ticket and a snapshot swap. K uses the pinned schema ROM,
the shared color table and the colors group's parser and conversion.
The resolver asks the owning registry for external color values.

## Role interface

| Rust | K entry or data | Owner |
|---|---|---|
| Column, set_column, column | Apple 0, Neutral 1, neutral argument to ks_style_roles_role_pair | Host atomic |
| role, role_of | ks_role, ks_style_roles_role_of | Immutable schema |
| is_css_system, web_accent, follows_accent, is_tint_role | ks_role_flags | Schema |
| is_known_reference | ks_style_roles_is_known_reference | Registry |
| role_pair, role_fallback | ks_style_roles_role_pair and ks_role_pair | Schema and supplied column |
| PlatformColor, platform | KsPlatformColor, ks_roles_platform_handle and ks_roles_parse_platform | Host owns immutable Arc objects |
| native_name_ok, intern_literals, parse_platform | ks_roles_native_chunk, ks_native_name_ok, ks_platform_literal, ks_parse_platform, ks_roles_intern, ks_platform_probe, ks_platform_slot | K probe and locked registry |
| references | ks_roles_reference_next and ks_style_roles_references | Registry snapshot |
| set_reported, reported, reported_generation | KsReportedTable, ks_roles_publish, ks_roles_read_report and atomic publication | Report owner |
| accent, tint | ks_style_roles_accent, ks_style_roles_tint | Schema |
| overridden | ks_style_roles_overridden, ks_roles_override | Bound session |
| AccentScope, authored_accent, scoped_accent, drop | KsAccentScope and ks_roles_accent_scope | Painting thread |
| accented, painted_accent, painted_override | ks_style_roles_accented, ks_style_roles_painted_accent, ks_style_roles_painted_override | Session and painting thread |
| ColorValue::themed, fallback, system_name | ks_roles_sample, ks_roles_clip, ks_color_value_themed, ks_color_value_fallback, ks_color_value_system_name | Resolver and child registry |
| theme_css, theme_property | ks_roles_theme_css, ks_roles_property_chunk, ks_theme_property | CSS call |
| SCHEME_COLOR, scheme_classes, scheme_color | KS_STYLE_ROLES_SCHEME_COLOR, ks_style_roles_scheme_classes, ks_style_roles_scheme_color | CSS call |
| overridden_canvas_text | ks_style_roles_overridden_canvas_text | Session |
| LiveProperties, live_properties, drop | KsLiveProperties and ks_roles_live | Thread, saved bit |
| reference_css | ks_roles_layers, ks_roles_request, ks_roles_attach, ks_roles_render and ks_style_roles_reference_css | CSS call and external gradient writer |
| session reexports | Defining entries below | Session |

## Session interface

| Rust | K entry or data | Owner |
|---|---|---|
| Roles, default, new, set | KsRoles, empty snapshot, KsRoleChange, ks_roles_apply, ks_roles_mark, ks_roles_commit, KsWideMark, KsHolder and KsKeep | Session |
| Roles::overrides, Roles::generation | ks_roles_overrides, KsRoles.generation | Session |
| bound, installed | ks_style_roles_session_bound with and without the strong binding, ks_roles_diagnostic, ks_roles_unbound, ks_roles_unbound_message | Thread and synchronized diagnostic log |
| RolesScope, bind, drop | KsRolesScope and ks_roles_scope | Thread |
| Installed, new, roles | KsInstalled indexes the borrowed reference list. Public Rc identity stays with the host | Host holder |
| install, Installed::install, uninstall, drop | ks_roles_order with add or remove action | Thread |
| overrides, generation, set_overrides | ks_roles_overrides, ks_roles_generation, ks_style_roles_session_set_overrides | Active session and thread hold |

## Limits and checks

Both rows remain partial. Rust supplies backing allocations, atomic
reservations, mutexes, lock poisoning, TLS, drop callbacks, reference
counts and Weak upgrades. It executes wide keep operations, performs
the requested caller diagnostic and debug panic, lends static names
and returns public Rust values. The overlay preserves the atomic column
switch. Packed lengths have the u32 ABI limit. See [research](research.md)
for coverage gaps and malformed cycles.

The Rust harness including its reference helpers and generated comparison
has 1,325 lines, the benchmark 27 and the adapters 879.
The six additional native boundary tests total 338 lines. These counts
exclude the Python drivers and generated bindings. None earns port credit.
[Named faults](oracle/named.json) and [sweeps](oracle/sweeps.tsv)
are bound to hashes of the K closure, compiler pin, tests and inputs.
The original six-file sweep is validated against its original
manifest, provider closure, compiler pin and inputs. Changes to that
graph invalidate the archive. The current session sweep supersedes the
original session result. The other five are unchanged. Added units are
checked separately with two jobs and 40 faults per file. From the
parent directory, run `python3 -B roles/oracle/residual.py registry.lsrk`
to check the registry sweep and its additional native controls.
The 92-line registry ABI test checks loans beyond the size of a local
K record array. The 33-line edits ABI test probes malformed loans and
empty edits. Use the same command with `edits.lsrk` to run it. The 30-line
chunks ABI test checks split names, including a multibyte boundary. Apply the same
command to session, views and lifetime for the remaining ABI probes.
The views check reconstructs the source list before lifetime was added
and requires that both focused dependencies agree modulo comments.
All test and binding code is excluded from coverage.
