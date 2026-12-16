pub fn trial() -> u32 {
    let mut shelf = Meshes::new().linear();
    let id = shelf.model(models()[0].clone()).0;
    a_models_materials_are_written_once_whatever_its_owners_at_two_sizes();
    seeded_a_material_for_each_record_is_refused();
    each_part_is_one_draw_of_its_own_indices_from_its_models_base_vertex();
    a_parts_colour_is_its_vertexs_times_its_tint_times_its_owners();
    two_views_tinting_different_parts_under_the_same_owner_stay_independent();
    id
}
