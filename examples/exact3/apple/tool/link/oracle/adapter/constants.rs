include!("abi/link.rs");
fn main() {
    for (index, name) in ["SLIDER_HOOKS", "REFRESH_HOOKS"].iter().enumerate() {
        let mut dst = vec![0; 4096];
        let n = at_link_hook(index as u32, &mut dst).unwrap();
        let text = std::str::from_utf8(&dst[..n as usize]).unwrap();
        println!("pub(super) const {name}: &str = {text:?};");
    }
    for (image, name) in [(false, "CLOCK_PREFIX"), (true, "IMAGE_PREFIX")] {
        let mut dst = [0; 64];
        let n = at_link_prefix(image, &mut dst).unwrap();
        let text = std::str::from_utf8(&dst[..n as usize]).unwrap();
        println!("const {name}: &str = {text:?};");
    }
}
