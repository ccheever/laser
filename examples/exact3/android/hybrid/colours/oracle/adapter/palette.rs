use crate::ah_k as k;
impl Session {
    pub fn set_dynamic_palette(&mut self, words: &[i32]) -> Result<bool, &'static str> {
        let mut next = DynamicPalette { words: [0; 24] };
        let old = palette(self.dynamic_colours.palette.as_ref());
        match k::ah_dynamic_colours_set_dynamic_palette(
            &raw(words),
            old,
            !self.roots.is_empty(),
            &mut next.words,
        )
        .unwrap()
        {
            -1 => Err("dynamic-palette.length: expected 24 ARGB role words"),
            0 => Ok(false),
            code => {
                self.dynamic_colours.palette = Some(next);
                if code == 2 {
                    self.pending_theme_refresh = true;
                }
                Ok(true)
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DynamicPalette {
    words: [u32; 24],
}
fn raw(words: &[i32]) -> Vec<u32> {
    words.iter().map(|&v| v as u32).collect()
}
fn palette(p: Option<&DynamicPalette>) -> &[u32] {
    p.map_or(&[], |p| &p.words[..])
}
impl DynamicPalette {
    pub fn from_words(words: &[i32]) -> Option<Self> {
        let mut dst = Self { words: [0; 24] };
        k::ah_dynamic_colours_from_words(&raw(words), &mut dst.words)
            .unwrap()
            .then_some(dst)
    }
    pub fn role(&self, role: MaterialRole, dark: bool) -> u32 {
        k::ah_dynamic_colours_role(&self.words, role as u32, dark).unwrap()
    }
}
fn role_follows_accent(role: ColourRole) -> bool {
    k::ah_role_follows_accent(role as u32).unwrap()
}
