# exact-game-steer in Laser K

The interface below is the implementation plan. [Coverage](coverage.csv) records what actually runs.
Run `./check.sh` from this directory in the lane. Use `./check.sh bench` for paired release samples.
The pinned Rust tree remains the oracle. Exported operations exchange fixed width scalars and borrowed slices.
K returns ordinary refusal before publication. A trap discards unpublished outputs with unknown charge.
The caller releases returned values. No retained pointer crosses the call boundary.
Re-exports use their defining row. Record fields and enum alternatives keep their Rust names in declaration order.
Constructors and methods use the owner prefix. Simple accessors project the corresponding field.

| Rust module and item | K target | State and publication |
|---|---|---|
| behaviours · `seek` | `st_seek` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `arrive` | `st_arrive` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `flee` | `st_flee` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `pursue` | `st_pursue` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `evade` | `st_evade` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `wander` | `st_wander` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `follow` | `st_follow` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `avoid` | `st_avoid` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `blend_weighted` | `st_blend_weighted` | Caller lends path, samples and candidates, K returns steer and cursor |
| behaviours · `blend_priority` | `st_blend_priority` | Caller lends path, samples and candidates, K returns steer and cursor |
| lib · `Steer` | `st_steer` | Caller owns limits, pose and returned steering |
| lib · `Steer::ZERO` | `st_steer_zero` | Caller owns limits, pose and returned steering |
| lib · `Steer::new` | `st_steer_new` | Caller owns limits, pose and returned steering |
| lib · `Plane` | `st_plane` | Caller owns limits, pose and returned steering |
| lib · `Plane::normal` | `st_plane_normal` | Caller owns limits, pose and returned steering |
| lib · `Plane::forward` | `st_plane_forward` | Caller owns limits, pose and returned steering |
| lib · `Fault` | `st_fault` | Caller owns limits, pose and returned steering |
| lib · `Limits` | `st_limits` | Caller owns limits, pose and returned steering |
| lib · `Limits::new` | `st_limits_new` | Caller owns limits, pose and returned steering |
| lib · `Limits::in_plane` | `st_limits_in_plane` | Caller owns limits, pose and returned steering |
| lib · `Limits::with_plane` | `st_limits_with_plane` | Caller owns limits, pose and returned steering |
| lib · `Limits::max_speed` | `st_limits_max_speed` | Caller owns limits, pose and returned steering |
| lib · `Limits::turn_rate` | `st_limits_turn_rate` | Caller owns limits, pose and returned steering |
| lib · `Limits::plane` | `st_limits_plane` | Caller owns limits, pose and returned steering |
| lib · `Limits::hz` | `st_limits_hz` | Caller owns limits, pose and returned steering |
| lib · `Limits::dt` | `st_limits_dt` | Caller owns limits, pose and returned steering |
| lib · `Limits::seeded` | `st_limits_seeded` | Caller owns limits, pose and returned steering |
| motion · `UNIT_TOLERANCE` | `st_unit_tolerance` | Motion call owns projected and widened intermediates |
| school · `SchoolScratch` | `st_school_scratch` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolScratch::new` | `st_school_scratch_new` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolRule` | `st_school_rule` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolRule::new` | `st_school_rule_new` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolRule::with_separation` | `st_school_rule_with_separation` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolRule::with_weights` | `st_school_rule_with_weights` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolRule::with_filter` | `st_school_rule_with_filter` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `SchoolWork` | `st_school_work` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `school_each` | `st_school_each` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `school_each_buffered` | `st_school_each_buffered` | School scratch owns projection and retained lists, caller publishes outputs |
| school · `school_each_counted` | `st_school_each_counted` | School scratch owns projection and retained lists, caller publishes outputs |
