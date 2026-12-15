# game/kinematic in Laser K

Experimental interface at Exact3 fa6a2bcc. Run ./check.sh in this directory for verification and ./check.sh bench for paired samples. See coverage.csv for implemented paths. The table specifies the intended interface, including pending entries. A failed call discards unpublished scratch. Ordinary refusals retain their reported progress.

## Ownership

- **lib** K controls revisions, work counters, feature flags and checkpoint policy. Core holds world resources and dispatches hooks.
- **character** K controls walk decisions and motion. Collide supplies query results. Core publishes poses and saved anchors.
- **touching** K orders pairs and determines contact changes. Core holds the saved paged map. Source handles remain opaque.
- **refusal** K selects failure codes and arguments. The host raises or displays a refusal.

## Interface

The owner of each row is specified by its module above. Public fields and cases travel with the enclosing type. Rust reexports share the original row.

| Module | Rust item | K name or boundary |
|---|---|---|
| lib | touching | module touching |
| lib | Body | kin_body |
| lib | Riding | kin_riding |
| lib | Limits | kin_limits |
| lib | register | kin_register |
| lib | Kinematic | kin_kinematic |
| lib | Work | kin_work |
| lib | Seed | kin_seed |
| lib | inject | kin_inject |
| lib | work | kin_work |
| lib | reset_work | kin_reset_work |
| character | OUT | kin_out |
| character | SLIDES | kin_slides |
| character | Character | kin_character |
| character | Character::new | kin_character_new |
| character | Character::in_plane | kin_character_in_plane |
| character | Walked | kin_walked |
| character | walk | kin_walk |
| character | walk_against | kin_walk_against |
| character | walk_among | kin_walk_among |
| character | walk_each | kin_walk_each |
| touching | Pair | kin_pair |
| touching | Pair::of | kin_pair_of |
| touching | Touching | kin_touching |
| touching | Touching::pairs | kin_touching_pairs |
| touching | Touching::len | kin_touching_len |
| touching | Touching::is_empty | kin_touching_is_empty |
| touching | Touching::contains | kin_touching_contains |
| touching | Touching::written | kin_touching_written |
| touching | Touching::depth | kin_touching_depth |
| touching | derived_written | kin_derived_written |
| touching | begin | kin_begin |
| touching | observed | kin_observed |
| touching | update | kin_update |
| touching | update_with | kin_update_with |
| lib | Limits::{PAIRS,BODIES,RIDING}, list, Capability::{name,checkpoint,restore,save,load,checkpoint_cost,as_any,as_any_mut} | kin_register, kin_restore, core registration and type erasure |
| touching | PagedResource::{paged_hash,paged_difference}, Data | core paged storage and codecs |
