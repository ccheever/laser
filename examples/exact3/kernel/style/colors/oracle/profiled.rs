use laser_style as k;
pub fn parse_profiled(text: &str) -> Option<ColorValue> {
    let mut tmp = vec![0; text.len()];
    let mut v = [0; 7];
    let (source, text) = DECLARED.with(|d| {
        let declared = d.borrow();
        let names = declared
            .iter()
            .flat_map(|(s, _, _)| (s.len() as u32).to_le_bytes().into_iter().chain(s.bytes()))
            .collect::<Vec<_>>();
        let css = super::Color::k_css(|dst| {
            k::ks_profile_parse(
                text.as_bytes(),
                &names,
                super::wide::limited(),
                &mut tmp,
                &mut v,
                dst,
            )
            .unwrap()
        })?;
        let source = if v[0] <= 12 {
            Source::Named(exact_color::PROFILES[v[0] as usize - 1].1)
        } else {
            let (_, src, intent) = &declared[v[0] as usize - 13];
            Source::Icc {
                src: src.clone(),
                intent: intent.clone(),
            }
        };
        Some((source, css))
    })?;
    let mut table = PROFILED.lock().ok()?;
    let found = table
        .iter()
        .position(|p| p.text == text && p.source == source)
        .unwrap_or(table.len());
    let id = k::ks_profile_slot(found as u32, table.len() as u32).unwrap();
    if id == u32::MAX {
        return None;
    }
    if id as usize == table.len() {
        table.push(Arc::new(ProfiledValue {
            source,
            text,
            components: v[2..2 + v[1] as usize]
                .iter()
                .map(|&x| f32::from_bits(x as u32))
                .collect(),
            alpha: f32::from_bits(v[6] as u32),
        }))
    }
    Some(ColorValue::Profiled(id as u16))
}
