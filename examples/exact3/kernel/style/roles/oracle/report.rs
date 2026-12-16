static REPORTED: RwLock<Vec<u64>> = RwLock::new(Vec::new());
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn reported_generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}
fn platform_count() -> u32 {
    PLATFORM.lock().map_or(0, |table| table.len() as u32)
}
pub fn is_known_reference(c: ColorValue) -> bool {
    k::ks_style_roles_is_known_reference(pack(Some(c)), platform_count()).unwrap()
}
pub fn reported(c: ColorValue, dark: bool) -> Option<Color> {
    let table = REPORTED.read().ok()?;
    let word = k::ks_style_roles_reported(&table, pack(Some(c)), dark).unwrap();
    (word >> 32 != 0).then_some(Color(word as u32))
}
pub fn set_reported(entries: impl IntoIterator<Item = (ColorValue, bool, Color)>) -> u64 {
    let input: Vec<_> = entries
        .into_iter()
        .map(|(c, dark, pixel)| {
            k::ks_role_report_word(pack(Some(c)), platform_count(), dark, pixel.0).unwrap()
        })
        .collect();
    let Ok(mut table) = REPORTED.write() else {
        return reported_generation();
    };
    let mut next = vec![0; 2560];
    let result = k::ks_reports(&table, &input, &mut next).unwrap();
    if result >> 32 != 0 {
        next.truncate(result as u32 as usize);
        *table = next;
        GENERATION.fetch_add(1, Ordering::AcqRel);
    }
    reported_generation()
}
static PLATFORM: Mutex<Vec<Arc<PlatformColor>>> = Mutex::new(Vec::new());
pub fn platform(id: u16) -> Option<Arc<PlatformColor>> {
    let table = PLATFORM.lock().ok()?;
    k::ks_style_roles_platform(id.into(), table.len() as u32)
        .unwrap()
        .then(|| table[id as usize].clone())
}
pub fn references(macos: bool) -> Vec<(ColorValue, Box<str>)> {
    let mut result = Vec::new();
    let mut add = |c, i, ios: &str, mac: &str| {
        let name = write_css(|dst| {
            k::ks_style_roles_references(i, macos, ios.as_bytes(), mac.as_bytes(), dst).unwrap()
        })
        .unwrap();
        if !name.is_empty() {
            result.push((c, name));
        }
    };
    for i in 0..COLOR_ROLES.len() {
        add(ColorValue::Role(i as u8), i as u32, "", "");
    }
    if let Ok(table) = PLATFORM.lock() {
        for (i, p) in table.iter().enumerate() {
            add(
                ColorValue::Platform(i as u16),
                256 + i as u32,
                p.ios.as_deref().unwrap_or(""),
                p.macos.as_deref().unwrap_or(""),
            );
        }
    }
    result
}
