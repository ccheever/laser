## For the lead

The world order uses vendor/base/007. Content deduplication
retains base_float and base_quote. The TOML provider's 16-word reader,
position, diagnostic and render modules are under vendor/toml. No shared
record change is needed. The initial six-group build succeeded.

For a build of world alone the compiler prints "N/M CheckIr sites approved
by Lean". The root checker currently expects "LEAN N/M", the spelling it
gets for multiple modules. Accept both if using that helper for a single
module. The group checker already does so.

Products can use at_build_target_world_archive for a manifest with optional
worlds, or at_world_archive for an ordered world map. The latter borrows a
byte per row for verification status. See README.md for the job layout and
ownership. Do not adopt an archive during a pending audit.

At e8e8008207, catalogue_inputs/vendor/base/toml/reader.lsrk and
world/vendor/toml/reader.lsrk now have identical snapshot 007 bytes and
16-word events. In oracle/combined.py, please apply scoped_toml to the
catalogue_inputs reader and config only when its reader has bt_stride 13.
The digest deduplication otherwise leaves just at_ci13_base_toml and
world sees no base_toml, base_toml_sorted or base_toml_get. Disabling the
rename in memory after comparing both readers let all 353 sources build
on 3214567e. No change to the frozen shared layouts is needed.
