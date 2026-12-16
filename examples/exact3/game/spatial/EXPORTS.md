# Spatial bounds for K callers

Vendor [shared/aabb.lsrk](shared/aabb.lsrk) unchanged beside the consumer.
It has no imports. Keep one copy in the module graph. These names, field
orders and parameter labels are stable.

| Rust | Public K layout or operation |
|---|---|
| `Aabb` | `Aabb(min: AabbPoint, max: AabbPoint)` |
| Each corner | `AabbPoint(x: f32, y: f32, z: f32)` |
| Construct from the six tree fields | `game_space_aabb(lo_x:, lo_y:, lo_z:, hi_x:, hi_y:, hi_z:)` |
| Append or replace a physical slot | `game_space_aabb_store(edit bounds:, slot:, value:) -> bool` |
| Copy a physical slot to a visitor | `game_space_aabb_find(bounds:, slot:, edit value:) -> bool` |

A scene tree, source index or changed path may hold an `Aabb` directly
or keep a parallel `Arena[Aabb]`. The caller resolves live slots and
owns the arena. Store replaces a slot below its length, appends at its
length and returns false on gaps or allocation refusal. Find returns
false for an absent slot and leaves the output unchanged. A successful
copy survives replacement of the original. Construction preserves all six
components without rounding, reordering or checking geometry.

```text
from "aabb.lsrk" import AabbPoint, Aabb, game_space_aabb_find

fn path_bound(paths: Arena[Aabb], slot: u32, edit path: Aabb) -> bool:
	return game_space_aabb_find(bounds: paths, slot:, edit value: path)
```

Pass the value to a named visitor directly. Existing scalar operations
can keep reading `min.x`, `min.y`, `min.z`, `max.x`, `max.y`, `max.z` in
that order. The [import test](oracle/aabb_test.lsrk) exercises both
directions through a separate K module.
