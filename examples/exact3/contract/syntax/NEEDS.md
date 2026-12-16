# Types owned by other crates

| Rust type or function | Owner | K surface needed | Waiting row | Lines |
| --- | --- | --- | --- | ---: |
| animation::Role, animation::Slots, animation::is_easing | exact-motion | MotionRole ordinals, MotionSlots initialization, motion_slots_fill, motion_slots_take and motion_animation_parse_is_easing | contract/syntax/src/scope/motion.rs | 156 |

The [motion implementation](../../motion/animation/animation_parse.lsrk)
has the three ABI entries. Its types live in
[types.lsrk](../../motion/types.lsrk). This dependency is satisfied
on the current join. The scope group vendors the required K subset
in [scope/slots.lsrk](scope/slots.lsrk), with its origin checked by
the group build. Keep the original operation names. The group is
done. No external Exact3 type currently blocks a lead coverage row.
Hasher and Formatter are caller interfaces in the Rust standard
library. The source path map belongs to contract/cli.
