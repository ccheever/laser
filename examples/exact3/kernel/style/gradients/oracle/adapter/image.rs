#[cfg(target_arch = "wasm32")]
static LINKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
pub fn link() {
    let linked = k::ks_gradient_link().unwrap();
    #[cfg(target_arch = "wasm32")]
    let _ = LINKED.set(linked);
    #[cfg(not(target_arch = "wasm32"))]
    assert!(linked);
}
impl BackgroundImage {
    pub fn parse(css: &str) -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        let linked = LINKED.get().copied().unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let linked = false;
        if !k::ks_background_image_parse(cfg!(target_arch = "wasm32"), linked).unwrap() {
            return None;
        }
        let mut parts = [0; 4];
        let count = k::ks_grad_open_image(
            cfg!(target_arch = "wasm32"),
            linked,
            css.as_bytes(),
            &mut parts,
        )
        .unwrap();
        if count > 4 {
            return None;
        }
        ks_parts(css, false, count, parts).ok().map(Self)
    }
    pub fn layers(&self) -> &[Gradient] {
        let n = k::ks_background_image_layers(u32::try_from(self.0.len()).unwrap()).unwrap();
        &self.0[..n as usize]
    }
    pub fn gradient(&self) -> Option<&Gradient> {
        let index = k::ks_background_image_gradient(u32::try_from(self.0.len()).unwrap()).unwrap();
        (index >> 32 != 0).then(|| &self.0[index as u32 as usize])
    }
}
