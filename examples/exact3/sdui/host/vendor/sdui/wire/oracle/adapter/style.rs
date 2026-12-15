use super::*;
macro_rules! setters{($($name:ident:$n:literal),*)=>{$(pub fn $name(self,v:u8)->Self{Self::raw(k::sw_with(self.bits(),$n,v.into()).unwrap())})*};}
macro_rules! names{($($name:ident:$n:literal),*)=>{$(pub fn $name(s:&str)->Option<u8>{id(k::sw_style_name($n,s.as_bytes()).unwrap())})*};}
impl StylePreset {
    fn bits(self) -> u64 {
        u64::from_le_bytes([
            self.surface,
            self.tone,
            self.emphasis,
            self.padding,
            self.gap,
            self.align,
            0,
            0,
        ])
    }
    fn raw(x: u64) -> Self {
        let [surface, tone, emphasis, padding, gap, align, ..] = x.to_le_bytes();
        Self {
            surface,
            tone,
            emphasis,
            padding,
            gap,
            align,
        }
    }
    pub fn is_empty(self) -> bool {
        k::sw_empty(self.bits()).unwrap()
    }
    pub fn validate(self) -> Res<()> {
        self.pack().map(drop)
    }
    pub fn pack(self) -> Res<u32> {
        let w = k::sw_pack(self.bits()).unwrap();
        (w != u32::MAX).then_some(w).ok_or(WireError::InvalidTag)
    }
    pub fn unpack(w: u32) -> Res<Self> {
        let x = k::sw_unpack(w).unwrap();
        (x != u64::MAX)
            .then(|| Self::raw(x))
            .ok_or(WireError::InvalidTag)
    }
    setters!(with_surface:0,with_tone:1,with_emphasis:2,with_padding:3,with_gap:4,with_align:5);
    names!(surface_from_name:0,tone_from_name:1,emphasis_from_name:2,spacing_from_name:3,align_from_name:5);
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StylePresetTable([u32; 65]);
impl Default for StylePresetTable {
    fn default() -> Self {
        Self::new()
    }
}
impl StylePresetTable {
    pub fn new() -> Self {
        Self([0; 65])
    }
    pub fn len(&self) -> usize {
        self.0[0] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn entries(&self) -> &[u32] {
        &self.0[1..1 + self.len()]
    }
    pub fn intern(&mut self, p: StylePreset) -> Res<u16> {
        let x = k::sw_intern(&mut self.0, p.bits()).unwrap();
        if x >= 256 {
            ok(x - 256)?
        }
        Ok(x as _)
    }
    pub fn get_word(&self, x: u16) -> u32 {
        k::sw_get_word(&self.0, x.into()).unwrap()
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut b = vec![0; 261];
        let i = k::sw_style_encode(&self.0, &mut b).unwrap();
        finish(b, i).unwrap()
    }
    pub fn decode(b: &[u8]) -> Res<Self> {
        let mut t = Self::new();
        ok(k::sw_style_decode(b, whole(b), &mut t.0).unwrap())?;
        Ok(t)
    }
}
