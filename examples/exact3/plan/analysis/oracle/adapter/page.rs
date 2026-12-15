use exact_plan::Value;
impl Default for Page {
    fn default() -> Self {
        Self::from_bits(0)
    }
}
fn run(op: u32, b: &[u8]) -> Vec<u8> {
    super::call(super::ffi::pa_page, op, b)
}
impl Page {
    pub fn from_bits(bits: u32) -> Self {
        let v = run(0, &bits.to_le_bytes());
        Self {
            hidden: v[0] != 0,
            background: [Some(false), Some(true), None][v[1] as usize],
            on_line: v[2] != 0,
            can_share: v[3] != 0,
            can_share_files: v[4] != 0,
            can_share_pictures: v[5] != 0,
            can_open_files: v[6] != 0,
            iframe_partition: v[7] != 0,
            has_focus: v[8] != 0,
            navigation: v[9],
            frozen: v[10] != 0,
            persisted: v[11] != 0,
            restores: u16::from_le_bytes([v[12], v[14]]),
            gpu_tier: v[13],
        }
    }
    pub fn bits(self) -> u32 {
        let p = self;
        let v = [
            p.hidden as u8,
            p.background.map_or(2, u8::from),
            p.on_line as u8,
            p.can_share as u8,
            p.can_share_files as u8,
            p.can_share_pictures as u8,
            p.can_open_files as u8,
            p.iframe_partition as u8,
            p.has_focus as u8,
            p.navigation,
            p.frozen as u8,
            p.persisted as u8,
            p.restores as u8,
            p.gpu_tier,
            (p.restores >> 8) as u8,
        ];
        u32::from_le_bytes(run(1, &v).try_into().unwrap())
    }
    pub fn in_background(self) -> bool {
        super::ffi::pa_background(self.bits()).unwrap()
    }
    pub fn field(self, name: &str) -> Option<Value> {
        super::value(&run(
            3,
            &[&self.bits().to_le_bytes()[..], name.as_bytes()].concat(),
        ))
    }
    pub fn gpu_tier(&self) -> &'static str {
        super::keyword(&run(4, &self.bits().to_le_bytes()), &GPU_TIERS)
    }
    pub fn navigation_type(&self) -> &'static str {
        super::keyword(
            &self.field("navigationType").unwrap().to_bytes(),
            &NAVIGATION_TYPES,
        )
    }
    pub fn visibility_state(self) -> &'static str {
        super::keyword(
            &self.field("visibilityState").unwrap().to_bytes(),
            &["visible", "hidden"],
        )
    }
}
