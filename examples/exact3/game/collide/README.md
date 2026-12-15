# exact-game-collide in Laser K

The interface below is the implementation plan. [Coverage](coverage.csv) records what actually runs.
Run `./check.sh` from this directory in the lane. Use `./check.sh bench` for paired release samples.
The pinned Rust tree remains the oracle. Exported operations exchange fixed width scalars and borrowed slices.
K returns ordinary refusal before publication. A trap discards unpublished outputs with unknown charge.
The caller releases returned values. No retained pointer crosses the call boundary.
Re-exports use their defining row. Record fields and enum alternatives keep their Rust names in declaration order.
Constructors and methods use the owner prefix. Simple accessors project the corresponding field.

| Rust module and item | K target | State and publication |
|---|---|---|
| contact · `Phase` | `co_phase` | Contact list owns stable pair order and validity |
| contact · `Contact` | `co_contact` | Contact list owns stable pair order and validity |
| contact · `Contact::new` | `co_contact_new` | Contact list owns stable pair order and validity |
| contact · `Contacts` | `co_contacts` | Contact list owns stable pair order and validity |
| contact · `Contacts::new` | `co_contacts_new` | Contact list owns stable pair order and validity |
| contact · `Contacts::new_seeded` | `co_contacts_new_seeded` | Contact list owns stable pair order and validity |
| contact · `Contacts::len` | `co_contacts_len` | Contact list owns stable pair order and validity |
| contact · `Contacts::is_empty` | `co_contacts_is_empty` | Contact list owns stable pair order and validity |
| contact · `Contacts::iter` | `co_contacts_iter` | Contact list owns stable pair order and validity |
| lib · `Collider` | `co_collider` | Capability owns marks, derived rows and work counts |
| lib · `Collider::new` | `co_collider_new` | Capability owns marks, derived rows and work counts |
| lib · `Collider::sensor` | `co_collider_sensor` | Capability owns marks, derived rows and work counts |
| lib · `Collider::at` | `co_collider_at` | Capability owns marks, derived rows and work counts |
| lib · `Collider::on` | `co_collider_on` | Capability owns marks, derived rows and work counts |
| lib · `Collider::touches` | `co_collider_touches` | Capability owns marks, derived rows and work counts |
| lib · `Derived` | `co_derived` | Capability owns marks, derived rows and work counts |
| lib · `register` | `co_register` | Capability owns marks, derived rows and work counts |
| lib · `Collide` | `co_collide` | Capability owns marks, derived rows and work counts |
| lib · `Work` | `co_work` | Capability owns marks, derived rows and work counts |
| lib · `Seed` | `co_seed` | Capability owns marks, derived rows and work counts |
| lib · `work` | `co_work` | Capability owns marks, derived rows and work counts |
| lib · `reset_work` | `co_reset_work` | Capability owns marks, derived rows and work counts |
| lib · `search_steps` | `co_search_steps` | Capability owns marks, derived rows and work counts |
| lib · `remove` | `co_remove` | Capability owns marks, derived rows and work counts |
| lib · `among` | `co_among` | Capability owns marks, derived rows and work counts |
| lib · `alive` | `co_alive` | Capability owns marks, derived rows and work counts |
| lib · `of` | `co_of` | Capability owns marks, derived rows and work counts |
| lib · `record` | `co_record` | Capability owns marks, derived rows and work counts |
| lib · `ask_again` | `co_ask_again` | Capability owns marks, derived rows and work counts |
| lib · `refresh` | `co_refresh` | Capability owns marks, derived rows and work counts |
| lib · `inject` | `co_inject` | Capability owns marks, derived rows and work counts |
| near · `Core::shifted` | `co_core_shifted` | Pair call owns witnesses and axis scratch |
| near · `Core::reach` | `co_core_reach` | Pair call owns witnesses and axis scratch |
| near · `Core::bounds` | `co_core_bounds` | Pair call owns witnesses and axis scratch |
| pair · `Touch` | `co_touch` | Pair call owns iteration and exhaustion |
| pair · `STEPS` | `co_steps` | Pair call owns iteration and exhaustion |
| pair · `overlaps` | `co_overlaps` | Pair call owns iteration and exhaustion |
| pair · `Found::touch` | `co_found_touch` | Pair call owns iteration and exhaustion |
| pair · `sweep` | `co_sweep` | Pair call owns iteration and exhaustion |
| pair · `sweep_traced` | `co_sweep_traced` | Pair call owns iteration and exhaustion |
| pair · `ray` | `co_ray` | Pair call owns iteration and exhaustion |
| pair · `ray_direction` | `co_ray_direction` | Pair call owns iteration and exhaustion |
| placed · `Shape` | `co_shape` | Checked placement owns core and radius |
| placed · `Unplaced` | `co_unplaced` | Checked placement owns core and radius |
| placed · `Placed` | `co_placed` | Checked placement owns core and radius |
| placed · `Placed::new` | `co_placed_new` | Checked placement owns core and radius |
| placed · `Placed::bounds` | `co_placed_bounds` | Checked placement owns core and radius |
| placed · `place_seeded` | `co_place_seeded` | Checked placement owns core and radius |
| source · `Part` | `co_part` | Source owns grid and revision, query borrows samples |
| source · `Part::cell` | `co_part_cell` | Source owns grid and revision, query borrows samples |
| source · `Part::index` | `co_part_index` | Source owns grid and revision, query borrows samples |
| source · `Part::as_cell` | `co_part_as_cell` | Source owns grid and revision, query borrows samples |
| source · `Part::as_index` | `co_part_as_index` | Source owns grid and revision, query borrows samples |
| source · `Source` | `co_source` | Source owns grid and revision, query borrows samples |
| source · `Source::owner` | `co_source_owner` | Source owns grid and revision, query borrows samples |
| source · `Source::on` | `co_source_on` | Source owns grid and revision, query borrows samples |
| source · `Source::sweep` | `co_source_sweep` | Source owns grid and revision, query borrows samples |
| source · `Source::overlaps` | `co_source_overlaps` | Source owns grid and revision, query borrows samples |
| source · `Changes` | `co_changes` | Source owns grid and revision, query borrows samples |
| source · `Changes::changes` | `co_changes_changes` | Source owns grid and revision, query borrows samples |
| source · `Heightfield` | `co_heightfield` | Source owns grid and revision, query borrows samples |
| source · `f32>::new` | `co_f32>_new` | Source owns grid and revision, query borrows samples |
| source · `f32>::versioned` | `co_f32>_versioned` | Source owns grid and revision, query borrows samples |
| source · `f32>::seeded` | `co_f32>_seeded` | Source owns grid and revision, query borrows samples |
| source · `Part::bits` | `co_part_bits` | Source owns grid and revision, query borrows samples |
| wide · `W` | `co_w` | Caller owns wide values and stack buffers |
| wide · `W::ZERO` | `co_w_zero` | Caller owns wide values and stack buffers |
| wide · `W::X` | `co_w_x` | Caller owns wide values and stack buffers |
| wide · `W::Y` | `co_w_y` | Caller owns wide values and stack buffers |
| wide · `W::Z` | `co_w_z` | Caller owns wide values and stack buffers |
| wide · `W::new` | `co_w_new` | Caller owns wide values and stack buffers |
| wide · `W::of` | `co_w_of` | Caller owns wide values and stack buffers |
| wide · `W::narrow` | `co_w_narrow` | Caller owns wide values and stack buffers |
| wide · `W::at` | `co_w_at` | Caller owns wide values and stack buffers |
| wide · `W::dot` | `co_w_dot` | Caller owns wide values and stack buffers |
| wide · `W::cross` | `co_w_cross` | Caller owns wide values and stack buffers |
| wide · `W::length` | `co_w_length` | Caller owns wide values and stack buffers |
| wide · `W::most` | `co_w_most` | Caller owns wide values and stack buffers |
| wide · `W::abs` | `co_w_abs` | Caller owns wide values and stack buffers |
| wide · `W::max` | `co_w_max` | Caller owns wide values and stack buffers |
| wide · `W::min` | `co_w_min` | Caller owns wide values and stack buffers |
| wide · `W::unit` | `co_w_unit` | Caller owns wide values and stack buffers |
| wide · `W::across` | `co_w_across` | Caller owns wide values and stack buffers |
| wide · `Few` | `co_few` | Caller owns wide values and stack buffers |
| wide · `Few::new` | `co_few_new` | Caller owns wide values and stack buffers |
| wide · `Few::push` | `co_few_push` | Caller owns wide values and stack buffers |
| wide · `Few::as_slice` | `co_few_as_slice` | Caller owns wide values and stack buffers |
| wide · `Few::as_mut_slice` | `co_few_as_mut_slice` | Caller owns wide values and stack buffers |
| wide · `below` | `co_below` | Caller owns wide values and stack buffers |
| wide · `above` | `co_above` | Caller owns wide values and stack buffers |
| wide · `outward` | `co_outward` | Caller owns wide values and stack buffers |
| world · `Filter` | `co_filter` | View owns batch scratch, caller owns published hits |
| world · `Filter::ALL` | `co_filter_all` | View owns batch scratch, caller owns published hits |
| world · `Filter::EVERY` | `co_filter_every` | View owns batch scratch, caller owns published hits |
| world · `Filter::layers` | `co_filter_layers` | View owns batch scratch, caller owns published hits |
| world · `Filter::except` | `co_filter_except` | View owns batch scratch, caller owns published hits |
| world · `Filter::sensors` | `co_filter_sensors` | View owns batch scratch, caller owns published hits |
| world · `Filter::allows` | `co_filter_allows` | View owns batch scratch, caller owns published hits |
| world · `Ray` | `co_ray` | View owns batch scratch, caller owns published hits |
| world · `Probe` | `co_probe` | View owns batch scratch, caller owns published hits |
| world · `Cast` | `co_cast` | View owns batch scratch, caller owns published hits |
| world · `Hit` | `co_hit` | View owns batch scratch, caller owns published hits |
| world · `Hit::new` | `co_hit_new` | View owns batch scratch, caller owns published hits |
| world · `Hit::of` | `co_hit_of` | View owns batch scratch, caller owns published hits |
| world · `Hit::order` | `co_hit_order` | View owns batch scratch, caller owns published hits |
| world · `Overlap` | `co_overlap` | View owns batch scratch, caller owns published hits |
| world · `Overlap::new` | `co_overlap_new` | View owns batch scratch, caller owns published hits |
| world · `Colliders` | `co_colliders` | View owns batch scratch, caller owns published hits |
| world · `Colliders::candidates` | `co_colliders_candidates` | View owns batch scratch, caller owns published hits |
| world · `Colliders::reader` | `co_colliders_reader` | View owns batch scratch, caller owns published hits |
| world · `Colliders::placed` | `co_colliders_placed` | View owns batch scratch, caller owns published hits |
| world · `Colliders::raycast` | `co_colliders_raycast` | View owns batch scratch, caller owns published hits |
| world · `Colliders::raycast_each` | `co_colliders_raycast_each` | View owns batch scratch, caller owns published hits |
| world · `Colliders::raycast_all` | `co_colliders_raycast_all` | View owns batch scratch, caller owns published hits |
| world · `Colliders::raycast_all_each` | `co_colliders_raycast_all_each` | View owns batch scratch, caller owns published hits |
| world · `Colliders::overlap` | `co_colliders_overlap` | View owns batch scratch, caller owns published hits |
| world · `Colliders::overlap_each` | `co_colliders_overlap_each` | View owns batch scratch, caller owns published hits |
| world · `Colliders::overlapping` | `co_colliders_overlapping` | View owns batch scratch, caller owns published hits |
| world · `Colliders::overlapping_each` | `co_colliders_overlapping_each` | View owns batch scratch, caller owns published hits |
| world · `Colliders::sweep` | `co_colliders_sweep` | View owns batch scratch, caller owns published hits |
| world · `Colliders::sweep_each` | `co_colliders_sweep_each` | View owns batch scratch, caller owns published hits |
| world · `Colliders::sweep_all` | `co_colliders_sweep_all` | View owns batch scratch, caller owns published hits |
| world · `Colliders::sweep_all_each` | `co_colliders_sweep_all_each` | View owns batch scratch, caller owns published hits |
| contact · Contacts Data, SavedField, IntoIterator | co_contacts_encode, decode, shape, iter | List lends ordered rows to writer |
| lib · list, Collide Capability | co_list, co_capability | Registration owns schema, restore invalidates dirty cursor |
