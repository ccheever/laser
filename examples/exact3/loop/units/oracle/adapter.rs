mod lo_port {
    use super::Platform;
    include!("lo_abi.rs");
    pub(super) fn gate(g: Option<bool>) -> bool {
        ffi::lo_units_gate(g.map_or(0, |v| 1 + v as u32)).unwrap()
    }
    pub(super) fn host(p: Option<Platform>) -> Platform {
        match ffi::lo_units_hourly_host(p.map_or(u32::MAX, |v| v as u32)).unwrap() {
            0 => Platform::Linux,
            1 => Platform::Macos,
            _ => unreachable!(),
        }
    }
    pub(super) fn price(m: Option<u64>, b: Option<u64>) -> u64 {
        assert!(m.is_some() || b.is_some());
        ffi::lo_units_price_value(m.is_some(), m.unwrap_or_default(), b.unwrap_or_default())
            .unwrap()
    }
    pub(super) fn hard(m: Option<u64>, b: Option<u64>, cpu: u64, wall: u64) -> bool {
        assert!(m.is_some() || b.is_some());
        ffi::lo_units_hard_over(
            m.is_some(),
            m.unwrap_or_default(),
            b.unwrap_or_default(),
            cpu,
            wall,
        )
        .unwrap()
    }
    pub(super) fn file(s: &str) -> Option<&str> {
        let n = ffi::lo_units_file(s.as_bytes()).unwrap();
        let start = "loop/tables/units/".len();
        (n != u32::MAX).then(|| &s[start..start + n as usize])
    }
    pub(super) fn control(s: &str) -> bool {
        ffi::lo_units_control(s.as_bytes()).unwrap()
    }
    pub(super) fn game(s: &str) -> bool {
        ffi::lo_units_game_path(s.as_bytes()).unwrap()
    }
    pub(super) fn literal(s: &str) -> bool {
        ffi::lo_units_literal(s.as_bytes()).unwrap()
    }
    pub(super) fn prepare(s: &str) -> bool {
        ffi::lo_units_prepare(s.as_bytes()).unwrap()
    }
}
