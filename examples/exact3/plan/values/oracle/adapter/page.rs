use plan_values_k as k;

impl Default for Page {
    fn default() -> Self {
        Self::from_bits(0)
    }
}

#[allow(missing_docs)]
impl Page {
    pub fn from_bits(bits: u32) -> Self {
        let mut f = [0; 14];
        assert!(k::plan_values_unpack(bits, &mut f).unwrap());
        Self {
            hidden: f[0] != 0,
            background: match f[1] {
                0 => None,
                n => Some(n == 2),
            },
            on_line: f[2] != 0,
            can_share: f[3] != 0,
            can_share_files: f[4] != 0,
            can_share_pictures: f[5] != 0,
            can_open_files: f[6] != 0,
            iframe_partition: f[7] != 0,
            has_focus: f[8] != 0,
            navigation: f[9] as u8,
            frozen: f[10] != 0,
            persisted: f[11] != 0,
            restores: f[12] as u16,
            gpu_tier: f[13] as u8,
        }
    }
    pub fn bits(self) -> u32 {
        k::plan_values_pack(&self.fields()).unwrap()
    }
    fn fields(self) -> [u32; 14] {
        [
            self.hidden as u32,
            self.background.map_or(0, |v| 1 + v as u32),
            self.on_line as u32,
            self.can_share as u32,
            self.can_share_files as u32,
            self.can_share_pictures as u32,
            self.can_open_files as u32,
            self.iframe_partition as u32,
            self.has_focus as u32,
            self.navigation as u32,
            self.frozen as u32,
            self.persisted as u32,
            self.restores as u32,
            self.gpu_tier as u32,
        ]
    }
    pub fn in_background(self) -> bool {
        k::plan_values_background(self.bits()).unwrap()
    }
    fn word(self, q: u32, words: &[&'static str]) -> &'static str {
        let mut b = [0; 14];
        let n = k::plan_values_answer(self.bits(), q, &[], &mut b).unwrap() as usize;
        words
            .iter()
            .copied()
            .find(|s| s.as_bytes() == &b[..n])
            .unwrap()
    }
    pub fn gpu_tier(&self) -> &'static str {
        self.word(1, &GPU_TIERS)
    }
    pub fn navigation_type(&self) -> &'static str {
        self.word(2, &NAVIGATION_TYPES)
    }
    pub fn visibility_state(self) -> &'static str {
        self.word(3, &["visible", "hidden"])
    }
    pub fn field(self, name: &str) -> Option<Value> {
        let mut b = [0; 14];
        match k::plan_values_answer(self.bits(), 0, name.as_bytes(), &mut b).unwrap() {
            u32::MAX => None,
            n @ (16 | 17) => Some(Value::Bool(n == 17)),
            n if n >= 32 => Some(Value::Number((n - 32) as f64)),
            n => Some(Value::str(core::str::from_utf8(&b[..n as usize]).unwrap())),
        }
    }
}

impl core::fmt::Debug for Page {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut output = [0; 1024];
        let n = k::plan_page_debug(&self.fields(), f.alternate(), &mut output).unwrap();
        f.write_str(core::str::from_utf8(&output[..n as usize]).unwrap())
    }
}
