use laser_style as k;

impl ViewportUnit {
    /// Supported wire order, a Rust associated constant.
    pub const ALL: [Self; 10] = [
        Self::Vw,
        Self::Vh,
        Self::Vmin,
        Self::Vmax,
        Self::Svw,
        Self::Svh,
        Self::Lvw,
        Self::Lvh,
        Self::Dvw,
        Self::Dvh,
    ];

    /// Convert the K spelling to a Rust static reference.
    pub fn name(self) -> &'static str {
        let bytes = k::ks_viewport_unit_name(self as u32).unwrap().to_le_bytes();
        match &bytes {
            b"vw\0\0" => "vw",
            b"vh\0\0" => "vh",
            b"vmin" => "vmin",
            b"vmax" => "vmax",
            b"svw\0" => "svw",
            b"svh\0" => "svh",
            b"lvw\0" => "lvw",
            b"lvh\0" => "lvh",
            b"dvw\0" => "dvw",
            b"dvh\0" => "dvh",
            _ => unreachable!(),
        }
    }

    /// Resolve against the supplied environment.
    pub fn basis(self, env: &Env) -> f32 {
        let (sw, sh) = env.screen.unwrap_or_default();
        f32::from_bits(
            k::ks_viewport_unit_basis(
                self as u32,
                env.viewport_width.to_bits(),
                env.viewport_height.to_bits(),
                env.screen.is_some(),
                sw.to_bits(),
                sh.to_bits(),
            )
            .unwrap(),
        )
    }
}

pub(super) fn parse(text: &str) -> Option<Dimension> {
    let v = k::ks_viewport_parse(text.as_bytes()).unwrap();
    if v.unit == u32::MAX {
        return None;
    }
    let i = k::ks_viewport_unit_all(v.unit).unwrap();
    Some(Dimension::Viewport(
        ViewportUnit::ALL[i as usize],
        f32::from_bits(v.valueBits),
    ))
}
