use exact_game_foliage::FoliageFieldProducer;
use exact_game_render_core::Renderer;
use exact_gpu_device::Capabilities;

#[test]
fn baked_registration() {
    assert!(cfg!(exact_baked_shaders));
    for cascades in 0..=3 {
        let mut renderer = Renderer::new(Capabilities::default(), 1, 1);
        renderer.add(FoliageFieldProducer::new(cascades));
        let shaders = renderer.shaders();
        assert_eq!(shaders.len(), 1);
        assert_eq!(shaders[0].name, "foliage-field");
        assert!(shaders[0].text.is_empty());
    }
}
