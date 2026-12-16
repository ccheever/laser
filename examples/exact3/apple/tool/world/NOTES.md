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

At 6c2d2711d8 the shared join uses the same TOML reader for world and
catalogue_inputs. The earlier rename problem is resolved. The unrestricted
build now reports duplicate NumDecimal, NumWidth and num_* declarations
from canvas/vendor/num and vendor/engine/core_plan/native/vendor. Please
deduplicate or scope these implementations in the root join. The same
build with only canvas omitted joined 408 sources, including world.
See oracle/controls/join-current.json.
