# Types owned by other crates

| Rust type or function | Owner | K surface needed | Waiting row | Lines |
| --- | --- | --- | --- | ---: |
| animation::Role, animation::Slots, animation::is_easing | exact-motion | MotionRole ordinals, MotionSlots initialization, motion_slots_fill, motion_slots_take and motion_animation_parse_is_easing | contract/syntax/src/scope/motion.rs | 156 |

The [motion implementation](../../motion/animation/animation_parse.lsrk)
has the three ABI entries. Its types live in
[types.lsrk](../../motion/types.lsrk). At b6a8643bd7 these are part
of motion's source join. Scope needs a public K module or a self-contained
vendor set for the three operations, including the numeric and word
helpers. The scope group is open. None of the four current partial rows
needs an external Exact3 type. Hasher and Formatter are caller interfaces
in the Rust standard library.
