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
        Self::check(css).ok()
    }
    pub fn layers(&self) -> &[Gradient] {
        let n = k::ks_background_image_layers(self.0.len() as u32).unwrap();
        &self.0[..n as usize]
    }
    pub fn gradient(&self) -> Option<&Gradient> {
        let index = k::ks_background_image_gradient(self.0.len() as u32).unwrap();
        (index >> 32 != 0).then(|| &self.0[index as u32 as usize])
    }
}
