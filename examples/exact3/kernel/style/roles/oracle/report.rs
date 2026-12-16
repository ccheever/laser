type Reports = (Vec<u32>, Vec<u32>, Vec<u64>);
static REPORTED: RwLock<Reports> = RwLock::new((Vec::new(), Vec::new(), Vec::new()));
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn reported_generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}
fn platform_count() -> u32 {
    PLATFORM.lock().map_or(0, |table| table.0.len() as u32)
}
pub fn is_known_reference(c: ColorValue) -> bool {
    k::ks_style_roles_is_known_reference(pack(Some(c)), platform_count()).unwrap()
}
pub fn reported(c: ColorValue, dark: bool) -> Option<Color> {
    let table = REPORTED.read().ok()?;
    let word =
        k::ks_style_roles_reported(&table.0, &table.1, &table.2, pack(Some(c)), dark).unwrap();
    (word >> 32 != 0).then_some(Color(word as u32))
}
pub fn set_reported(entries: impl IntoIterator<Item = (ColorValue, bool, Color)>) -> u64 {
    let mut input = vec![u64::MAX; 2560];
    for (c, dark, pixel) in entries {
        assert!(k::ks_roles_collect_report(
            &mut input,
            pack(Some(c)),
            platform_count(),
            dark,
            pixel.0
        )
        .unwrap());
    }
    let Ok(mut table) = REPORTED.write() else {
        return reported_generation();
    };
    let (mut ids, mut tags, mut bits) = (vec![0; 2560], vec![0; 2560], vec![0; 2560]);
    let result = k::ks_style_roles_set_reported(
        &table.0,
        &table.1,
        &table.2,
        &input,
        &mut vec![0; table.0.len()],
        &mut vec![0; 2560],
        &mut ids,
        &mut tags,
        &mut bits,
    )
    .unwrap();
    assert!(result >> 32 <= 1);
    if result >> 32 != 0 {
        let n = result as u32 as usize;
        ids.truncate(n);
        tags.truncate(n);
        bits.truncate(n);
        *table = (ids, tags, bits);
        GENERATION.fetch_add(1, Ordering::AcqRel);
    }
    reported_generation()
}
// The Arc handles are foreign public identities. The other four buffers
// are initialized backing storage edited exclusively by the K registry.
type Platforms = (
    Vec<Arc<PlatformColor>>,
    Vec<k::KsPlatformColor>,
    Vec<u32>,
    Vec<u32>,
    Vec<u64>,
);
static PLATFORM: std::sync::LazyLock<Mutex<Platforms>> = std::sync::LazyLock::new(|| {
    Mutex::new((
        Vec::new(),
        vec![Default::default(); 1024],
        vec![0; 1024],
        vec![0; 1024],
        vec![0; 1024],
    ))
});
pub fn platform(id: u16) -> Option<Arc<PlatformColor>> {
    let registry = PLATFORM.lock().ok()?;
    k::ks_style_roles_platform(id.into(), registry.0.len() as u32)
        .unwrap()
        .then(|| registry.0[registry.1[id as usize].text as usize].clone())
}
pub fn references(macos: bool) -> Vec<(ColorValue, Box<str>)> {
    let guard = PLATFORM.lock().ok();
    let rows = guard.as_ref().map_or(&[][..], |r| &r.1[..r.0.len()]);
    let mut result = Vec::new();
    let mut cursor = 0;
    loop {
        let i = k::ks_roles_reference_next(rows, cursor, macos).unwrap();
        if i == u32::MAX {
            return result;
        }
        assert!(i >= cursor);
        cursor = i + 1;
        let (c, ios, mac) = if i < 256 {
            (ColorValue::Role(i as u8), "", "")
        } else {
            let slot = (i - 256) as usize;
            let p = &guard.as_ref().unwrap().0[rows[slot].text as usize];
            (
                ColorValue::Platform(slot as u16),
                p.ios.as_deref().unwrap_or(""),
                p.macos.as_deref().unwrap_or(""),
            )
        };
        let name = write_css(|dst| {
            k::ks_style_roles_references(i, macos, ios.as_bytes(), mac.as_bytes(), dst).unwrap()
        })
        .unwrap();
        result.push((c, name));
    }
}
