pub fn named(text: &str) -> Option<&'static crate::Metric> {
    crate::METRICS.get(laser_style::ks_len_named(text.as_bytes()).unwrap() as usize)
}
pub fn length_in(index: usize, column: Column, em: f32, rem: f32) -> Option<f32> {
    let _ = &crate::METRICS[index];
    let mut v = [0.];
    laser_style::ks_len_metric(index as u32, column as u32, false, em, rem, &mut v)
        .unwrap()
        .then_some(v[0])
}
pub fn number_in(index: usize, column: Column) -> Option<f32> {
    let _ = &crate::METRICS[index];
    let mut v = [0.];
    laser_style::ks_len_metric(index as u32, column as u32, true, 0., 0., &mut v)
        .unwrap()
        .then_some(v[0])
}

const OVERRIDES: [&str; 2] = ["-exact-secondary-grouped-background", "-exact-separator"];

fn borrowed(metric: &crate::Metric, column: Column) -> &'static str {
    let MetricValue::Text(t) = value(metric, column) else {
        unreachable!()
    };
    t
}

fn selected(id: StyleId, s: &str) -> Option<Option<StyleValue<'static>>> {
    let index = laser_style::ks_len_named(s.as_bytes()).unwrap();
    let metric = crate::METRICS.get(index as usize)?;
    let col = column();
    let probe = laser_style::ks_len_override(col as u32, metric.name.as_bytes()).unwrap();
    let active = probe
        .checked_sub(1)
        .and_then(|i| roles::role(OVERRIDES[i as usize]))
        .and_then(roles::overridden)
        .is_some();
    let mut n = [0.];
    let code = laser_style::ks_len_select(index, col as u32, id.bit(), active, &mut n).unwrap();
    Some(match code {
        0 => None,
        1 => Some(StyleValue::Number(n[0])),
        2 => Some(StyleValue::Text(borrowed(metric, col).into())),
        3 => Some(StyleValue::Auto),
        4 => Some(StyleValue::Percent(n[0])),
        5 | 6 => Some(StyleValue::Text(OVERRIDES[code as usize - 5].into())),
        _ => unreachable!(),
    })
}

// The caller can lend a Metric outside the static array.
pub fn value(metric: &crate::Metric, column: Column) -> MetricValue {
    let slot = laser_style::ks_len_column(column as u32, false).unwrap();
    [
        metric.web,
        metric.ios,
        metric.macos,
        metric.neutral,
        metric.material,
        metric.terminal,
    ][slot as usize]
}
