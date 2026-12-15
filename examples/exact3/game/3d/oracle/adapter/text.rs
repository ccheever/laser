// The macro's BYTES and the fixture's KEPT are Rust constants. Their
// contents come from the K library at overlay construction time.
#[cfg(not(exact_baked_shaders))]
macro_rules! shader {
    ($path:literal) => {
        include_str!(concat!("kept/", $path, ".txt"))
    };
}
#[cfg(exact_baked_shaders)]
macro_rules! shader {
    ($path:literal) => {
        include_str!("kept/baked.txt")
    };
}
pub(crate) use shader;

#[cfg(test)]
const fn keep(text: &str, dst: &mut [u8]) -> usize {
    let input = include_bytes!("kept/fixture.src");
    let result = include_bytes!("kept/fixture.src.txt");
    assert!(input.len() == text.len());
    let mut i = 0;
    while i < input.len() {
        assert!(input[i] == text.as_bytes()[i]);
        i += 1;
    }
    i = 0;
    while i < result.len() && i < dst.len() {
        dst[i] = result[i];
        i += 1;
    }
    result.len()
}
#[cfg(test)]
const fn kept<const N: usize>(text: &str) -> [u8; N] {
    let mut dst = [0; N];
    keep(text, &mut dst);
    dst
}
#[cfg(test)]
mod tests;
