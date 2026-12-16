pub fn named(text: &str) -> Option<&'static crate::Metric> {
    crate::METRICS.get(laser_style::ks_len_named(text.as_bytes()).unwrap() as usize)
}
pub fn length_in(index: usize, column: Column, em: f32, rem: f32) -> Option<f32> {
    let metric = &crate::METRICS[index];
    debug_assert_eq!(metric.kind, crate::MetricKind::Length, "{}", metric.name);
    let mut v = [0.];
    laser_style::ks_len_metric(index as u32, column as u32, false, em, rem, &mut v)
        .unwrap()
        .then_some(v[0])
}
pub fn number_in(index: usize, column: Column) -> Option<f32> {
    let metric = &crate::METRICS[index];
    debug_assert_eq!(metric.kind, crate::MetricKind::Number, "{}", metric.name);
    let mut v = [0.];
    laser_style::ks_len_metric(index as u32, column as u32, true, 0., 0., &mut v)
        .unwrap()
        .then_some(v[0])
}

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
    use crate::ColorValue::*;
    let role = laser_style::ks_len_probe(col as u32, metric.name.as_bytes()).unwrap();
    let mut bytes = [0; 64];
    let length = if let Some(v) = u8::try_from(role).ok().and_then(roles::overridden) {
        let (tag, a, b, c, d) = match v {
            Fixed(x) => (0, x.0, 0, 0, 0),
            LightDark(x, y) => (1, x.0, y.0, 0, 0),
            Role(id) => (2, u32::from(id), 0, 0, 0),
            Platform(id) => (3, u32::from(id), 0, 0, 0),
            Wide(id) => (4, u32::from(id), 0, 0, 0),
            Moving(x, t) => (
                5,
                x[0] as u16 as u32,
                x[1] as u16 as u32,
                x[2] as u16 as u32,
                t as u32,
            ),
            Profiled(id) => (6, u32::from(id), 0, 0, 0),
        };
        laser_style::ks_len_role_answer(
            col as u32,
            metric.name.as_bytes(),
            role,
            tag,
            a,
            b,
            c,
            d,
            &mut bytes,
        )
        .unwrap() as usize
    } else {
        0
    };
    let active = length != 0;
    let mut n = [0.];
    let code = laser_style::ks_len_select(index, col as u32, id.bit(), active, &mut n).unwrap();
    Some(match code {
        0 => None,
        1 => Some(StyleValue::Number(n[0])),
        2 => Some(StyleValue::Text(borrowed(metric, col).into())),
        3 => Some(StyleValue::Auto),
        4 => Some(StyleValue::Percent(n[0])),
        5 | 6 => Some(StyleValue::Text(
            std::str::from_utf8(&bytes[..length])
                .unwrap()
                .to_owned()
                .into(),
        )),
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
