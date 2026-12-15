use crate::k;

// The public interface returns static borrows. Materialize K's constant
// byte pool once, keeping the choice of both offsets in K on every call.
fn word(at: u32) -> &'static str {
    static WORDS: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let bytes = WORDS.get_or_init(|| {
        (0..k::lx_word_count().unwrap())
            .map(|i| k::lx_key_byte(i).unwrap())
            .collect()
    });
    let s = &bytes[at as usize..];
    std::str::from_utf8(&s[..s.iter().position(|b| *b == 0).unwrap()]).unwrap()
}

pub fn key(code: u32, shift: bool) -> Option<(&'static str, &'static str)> {
    let place = k::lx_key(code, 0).unwrap();
    (place != 0).then(|| {
        (
            word(place),
            word(k::lx_key(code, 1 + u32::from(shift)).unwrap()),
        )
    })
}
