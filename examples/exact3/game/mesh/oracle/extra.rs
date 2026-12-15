// Exercise the alternate pipeline constructor through its public API.
#[test]
fn linear_producer_rejects_an_empty_model() {
    use exact_game_mesh::{Meshes, Model};
    let panic = std::panic::catch_unwind(|| {
        Meshes::new().linear().model(Model {
            vertices: vec![],
            indices: vec![],
            parts: vec![],
        })
    })
    .unwrap_err();
    assert_eq!(
        panic.downcast_ref::<String>().unwrap(),
        "model 0 has 0 parts: a model has from 1 to 256"
    );
}
