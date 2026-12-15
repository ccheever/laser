use exact_kernel_style::{
    control as ctl, decorations as d,
    mono_text::{AxisOffer, InlineBox, Monospace, Paragraph, TextMetrics, TextRun, TextStyle},
    *,
};
fn lookup(mode: u32, s: &str) -> u32 {
    match mode {
        0 => TextDecorationLine::from_css(s).map(|v| v as u32),
        1 => ScrollSnapType::from_css(s).map(|v| v as u32),
        2 => ScrollSnapAlign::from_css(s).map(|v| v as u32),
        _ => TouchAction::from_name(s).map(|v| v as u32),
    }
    .unwrap_or(u32::MAX)
}
fn flags(mode: u32, id: u32) -> u32 {
    match mode {
        1 => {
            let t = ScrollSnapType::ALL[id as usize];
            let (x, y) = t.axes();
            x as u32 | ((y as u32) << 1) | ((t.mandatory() as u32) << 2)
        }
        2 => {
            let a = ScrollSnapAlign::ALL[id as usize];
            let val = |v| a.along(v).map_or(255, |x| x as u32);
            val(true) | (val(false) << 8)
        }
        3 => {
            let t = TouchAction::ALL[id as usize];
            t.pans() as u32 | ((t.pinch_zoom() as u32) << 8)
        }
        _ => u32::MAX,
    }
}
const ERRORS:[&str;5]=[
 "each feature is a quoted tag, as `\"cv05\"`, then an optional value; features are separated by commas",
 "a feature's tag is exactly four printable ASCII characters, as `\"tnum\"`",
 "a feature's tag is a string on one line",
 "a feature's value is a non-negative integer, `on` or `off`",
 "at most 16 distinct features in one font-feature-settings"];
fn font(s: &str, axes: bool) -> (u32, Vec<u32>, String, u64) {
    if axes {
        let Some(v) = FontVariations::parse(s) else {
            return (22, vec![], String::new(), u64::MAX);
        };
        (
            v.axes().len() as u32,
            v.axes()
                .iter()
                .flat_map(|&(t, n)| [t, n.to_bits()])
                .collect(),
            v.css(),
            v.get(b"wght").map_or(u64::MAX, |x| x.to_bits() as u64),
        )
    } else {
        let result = FontFeatures::check(s);
        assert_eq!(
            result.as_ref().ok(),
            FontFeatures::parse(s).as_ref(),
            "{s:?}"
        );
        match result {
            Ok(v) => (
                v.features().len() as u32,
                v.features().iter().flat_map(|&(t, n)| [t, n]).collect(),
                v.css(),
                v.get(b"wght").map_or(u64::MAX, u64::from),
            ),
            Err(e) => (
                17 + ERRORS
                    .iter()
                    .position(|x| *x == e)
                    .unwrap_or_else(|| panic!("{e}")) as u32,
                vec![],
                String::new(),
                u64::MAX,
            ),
        }
    }
}
fn floats(m: TextMetrics) -> [u32; 4] {
    [
        m.width.to_bits(),
        m.height.to_bits(),
        m.first_baseline.unwrap_or_default().to_bits(),
        m.first_baseline.is_some() as u32,
    ]
}
fn layout(input: &str, meta: usize) -> (Monospace, Paragraph, AxisOffer, Vec<TextRun<'_>>) {
    let mut style = TextStyle::initial();
    style.font_size = [8., 12., 15.5, 0.][meta % 4];
    let mut p = Paragraph::initial(style);
    p.white_space = WhiteSpace::ALL[meta % 5];
    p.overflow_wrap = OverflowWrap::ALL[(meta / 5) % 3];
    p.line_clamp = ((meta / 15) % 4) as u32;
    p.text_box_trim = TextBoxTrim::ALL[(meta / 60) % 4];
    p.text_box_edge = TextBoxEdge::ALL[(meta / 240) % 7];
    let w = match (meta / 1680) % 5 {
        0 => AxisOffer::MinContent,
        1 => AxisOffer::MaxContent,
        2 => AxisOffer::Definite(0.),
        3 => AxisOffer::Definite(25.),
        _ => AxisOffer::Definite(100.),
    };
    let mut runs = Vec::new();
    for (i, word) in input.split('|').enumerate() {
        let mut style = style;
        if i % 2 == 1 {
            style.font_size = 19.;
            style.letter_spacing = 0.25
        }
        if i % 3 == 2 {
            style.line_height = Some(15.)
        }
        let mut run = TextRun::new(word, style);
        if word == "@" {
            run.inline = Some(InlineBox {
                width: 13.,
                height: 27.,
                align: VerticalAlign::ALL[(meta / 7) % 4],
                shift: 1.5,
            })
        }
        if meta & 1 != 0 {
            run.edges.start = 2.;
            run.edges.end = 1.;
        }
        runs.push(run)
    }
    (Monospace::default(), p, w, runs)
}
fn props(words: [&str; 4]) -> PropList {
    let mut p = PropList::new();
    for (key, v) in [PropId::Min, PropId::Max, PropId::Step, PropId::Value]
        .into_iter()
        .zip(words)
    {
        p.set(key, v.into());
    }
    p
}
fn pack_range(v: d::Range) -> u64 {
    v.start as u64 | ((v.end as u64) << 32)
}
include!("pt_pack.inc");
