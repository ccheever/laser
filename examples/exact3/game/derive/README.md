# exact-game-derive in Laser K

The public boundary is a declaration, after Rust syntax has been parsed.
K callers supply field and section tables directly. See [EXPORTS.md](EXPORTS.md).
The interfaces below are the implementation plan. [coverage.csv](coverage.csv)
records what has actually passed.

| Rust public item | K counterpart | Owner and lifetime |
|---|---|---|
| derive_data / Data::shape, Named, Printed, SavedField | GdrField, gdr_layout, gdr_id, gdr_print, gdr_variant | K resolves tags, checks declarations, computes identity, layout and inline eligibility. Caller retains immutable declaration and published graph. |
| Data::about | GdrAbout, gdr_about | K validates and projects metadata. Caller owns UTF-8 pool, defaults, units and hints. |
| Data::encode, decode, skip | gdr_encode, gdr_decode, gdr_skip and game/data graph operations | K walks values, validates fields and reports first refusal and position. Caller supplies storage and publishes only success. Type-specific field implementations remain with their defining crate. |
| components / Component, Stored, Saved, Derived, WrittenBy, Resource, list, Look::until | gdr_section, gdr_member, gdr_component, gdr_deadline | K assigns groups, indices, class, writer, track membership and deadline. Caller owns list, field bindings and typed rebuild callbacks. |
| assets / handles and ASSETS | gdr_asset | K resolves handle and declaration facts. Caller retains declaration order, paths and source spans. |
| development_commands / DevelopmentCommands::NAME | gdr_commands, gdr_qualified | K checks declaration and qualifies the name. Build supplies module and flags. |
| development_only, development | gdr_development | K selects visibility. Rust cfg removes Rust tokens. |
| look_bytes | gdr_bake | K validates presence, identity and digest. Build owns env, include and static rows. |

Rust keeps proc_macro integration, syn parsing and spans, quote emission,
type resolution, trait implementations and compile-time diagnostics.
In particular the Rust token entry points in lib.rs, assets::expand,
data::derive, list::expand, development::commands and development::only
remain host scaffolding. No K build needs Rust declarations.

Run `./check.sh` with the environment in ../../PORTING.md and RUST_TREE
pointing at the pinned export. `./check.sh bench` times paired two-track
deadline reductions, alternating order on identical inputs. Report raw
nanoseconds and working storage. This experiment does not replace shipping Rust.
