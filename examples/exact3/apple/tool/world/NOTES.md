## For the lead

The world order uses vendor/base/006 like diagnostics. Content deduplication
retains base_float and base_quote. The TOML provider's 16-word reader,
position, diagnostic and render modules are under vendor/toml. No shared
record change is needed. The combined build succeeded with all six groups.

For a build of world alone the compiler prints "N/M CheckIr sites approved
by Lean". The root checker currently expects "LEAN N/M", the spelling it
gets for multiple modules. Accept both if using that helper for a single
module. The group checker already does so.

Products can use at_build_target_world_archive for a manifest with optional
worlds, or at_world_archive for an ordered world map. The latter borrows a
byte per row for verification status. See README.md for the job layout and
ownership. Do not adopt an archive during a pending audit.
