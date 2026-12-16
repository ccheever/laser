fn main() {
    exact_origin_state::audit::require_place();
    exact_origin_state::audit::require_wall();
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tree/apps/notebook/app.contract");
    let opened = contract::compile_path_collection_mapped(&path)
        .unwrap()
        .plan;
    assert!(exact_plan::collection::notebook_write_stamps(&opened));
    assert!(exact_origin_state::notebook_write_stamps(&opened));
}
