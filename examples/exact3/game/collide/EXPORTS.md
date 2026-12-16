# Collision exports

Vendor [shared/collider.lsrk](shared/collider.lsrk) unchanged. It has no imports.
The names, field order, tag values and signatures below are fixed. See
[check_collider.lsrk](shared/check_collider.lsrk) for a direct importing client.

| Rust type | K type | Payload in declaration order |
|---|---|---|
| `Shape` | `CoShape` | Six u32 fields named `tag, radius, half_height, half_x, half_y, half_z`. Tag 0 is a sphere, 1 a capsule along Y, 2 a box. Constructors zero the unused fields. |
| `Collider` | `CoCollider` | `shape: CoShape`, then six u32 fields named `offset_x, offset_y, offset_z, on, touches, sensor`. Masks keep all 32 bits. Sensor is 0 or 1. |

Dimensions and offsets store binary32 words. Read with `f32_from_bits`. Storage
preserves signed zeros, infinities and NaN payloads. Placement checks sizes
and poses separately. The saved component is `exact.collide.collider`, with
shape `exact.collide.shape`. These records are the typed K projection, not a
promise about Rust enum layout or a wire encoding.

## Registered World columns

Borrow an aligned window of the registered component payload, live entity
generations and Collider presence words from the same World revision. The
caller keeps the page and registration live. For an exclusive write it
admits the entity, detaches shared backing and handles World revision marks.
Start a fresh window on an occupancy word boundary or rebase its presence
bits to row zero. Supply `first`, the absolute index of row zero, and a u64
`id` in the P3BodyRow convention, generation high and index low.

| Public operation | Contract |
|---|---|
| `co_collider_find(rows, generations, present, first, id)` | Returns a zero-based slot or `rows.len` for a missing bit, stale generation, different generation column length, missing word or out-of-window index. Read `rows[slot]` only on success. |
| `co_collider_read(rows, generations, present, first, id, edit dst)` | Finds and copies one descriptor. A miss or malformed input returns false without changing the destination. |
| `co_collider_payload(rows, slot, edit dst)` | Copies an already admitted row by slot. Both copy operations require exactly ten u32 words and reject invalid tags and sensor values. |
| `co_collider_store(edit rows, generations, edit present, first, id, value)` | Creates or replaces a row and sets its bit. A bad address, tag or sensor returns false with both loans unchanged. |
| `co_collider_remove(generations, edit present, first, id)` | Clears only the matching presence bit. Returns false for a miss. Payload bytes in an absent slot are unspecified. |
| `co_sphere(radius)`, `co_capsule(radius, half_height)`, `co_box(half_x, half_y, half_z)` | Construct the corresponding shape from raw words. |
| `co_collider_new(shape)`, `co_collider_sensor(shape)` | Origin offset, on layer 1, touches all layers, ordinary or sensor. |
| `co_collider_at(c, x, y, z)`, `co_collider_on(c, mask)`, `co_collider_touches(c, mask)` | Return a modified copy. Store the result to publish it. |
| `co_collider_allows(a, b)` | For two present rows, the physics 3D Proxy test requires both directional mask overlaps. A missing proxy collider disallows the pair. |
| `co_collider_trigger(a, b)` | At least one sensor and either directional mask overlap. |

For a page with 512 rows, use 512 generations and eight u64 presence words.
Slot 64 uses bit zero of word one. The row lookup performs no allocation
and retains no borrow. A reader may branch on `c.shape.tag` and read
`c.shape.radius`, `c.shape.half_height` or the three half extents, in addition
to the offset, layer and sensor fields. World registration, open game types
and the physics consumer's adoption stay with their respective owners.

## Compact read result

Words 0 through 3 are the shape tag and three dimension words. A sphere
has radius and two zeros, a capsule has radius, half height and zero, and
a box has half extents x, y and z. Words 4 through 6 hold the offset.
Words 7 through 9 hold `on`, `touches` and `sensor`. A K caller can use
`co_collider_find` and read the nested record directly to avoid copying.
