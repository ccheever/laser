use std::sync::OnceLock;

fn property_text(id: StyleId) -> &'static str {
    static DATA: OnceLock<Vec<String>> = OnceLock::new();
    &DATA.get_or_init(|| {
        StyleId::ALL
            .iter()
            .map(|&id| web_string(128, |buf| k::web_styles_name(id as u32, true, buf).unwrap()))
            .collect()
    })[id as usize]
}
fn printer(code: u32) -> Printer {
    use Printer::*;
    [
        Keyword, Color, Number, Px, Length, LineHeight, Bits, Text, FontStack, Clamp, Percent,
    ][code as usize]
}
pub(crate) fn disposition(id: StyleId) -> Disposition {
    let code = k::web_styles_disposition(id as u32).unwrap();
    match code & 255 {
        0 => Disposition::Print(printer(code >> 8)),
        1 => Disposition::Behaviour(property_text(id)),
        2 => Disposition::MergedInto(StyleId::ALL[(code >> 8) as usize]),
        3 => Disposition::NotYet(property_text(id)),
        _ => unreachable!(),
    }
}
pub(crate) struct StyleRows;
pub(crate) const STYLES: StyleRows = StyleRows;
type Entry = (StyleId, &'static str, Printer);
impl StyleRows {
    fn all(&self) -> &'static [Entry] {
        static DATA: OnceLock<Vec<Entry>> = OnceLock::new();
        DATA.get_or_init(|| {
            (0..)
                .map_while(|i| {
                    let id = *StyleId::ALL.get(k::web_styles_rows(i).unwrap() as usize)?;
                    let Disposition::Print(p) = disposition(id) else {
                        panic!()
                    };
                    Some((id, property_text(id), p))
                })
                .collect()
        })
    }
    pub(crate) fn iter(&self) -> std::slice::Iter<'static, Entry> {
        self.all().iter()
    }
}
impl IntoIterator for &StyleRows {
    type Item = &'static Entry;
    type IntoIter = std::slice::Iter<'static, Entry>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
pub(crate) fn unsupported(id: StyleId) -> String {
    web_string(96, |dst| k::web_styles_unsupported(id as u32, dst).unwrap())
}
pub(crate) fn pattern_length(id: StyleId) -> bool {
    k::web_styles_pattern_length(id as u32).unwrap()
}
pub(crate) fn part(id: StyleId) -> Option<(&'static str, StyleId)> {
    let row = k::web_styles_part(id as u32).unwrap();
    if row == 0 {
        return None;
    }
    Some((
        ["", ":active", "::placeholder"][(row & 255) as usize],
        StyleId::ALL[(row >> 8) as usize],
    ))
}
#[derive(Default)]
pub(crate) struct LayoutDefaults(k::WebLayoutDefaults);
impl LayoutDefaults {
    pub fn mark(
        &mut self,
        tag: &str,
        heading: bool,
        button: bool,
        declared: StyleMask,
    ) -> Option<&'static str> {
        use StyleId::*;
        let flags = [
            MarginTop,
            MarginRight,
            MarginBottom,
            MarginLeft,
            BoxSizing,
            Width,
        ]
        .iter()
        .enumerate()
        .fold(0, |bits, (i, &id)| bits | ((declared.has(id) as u32) << i));
        let code = k::web_styles_mark(tag.as_bytes(), heading, button, flags).unwrap();
        self.0 = k::web_styles_layout_add(self.0, code as u32).unwrap();
        match code {
            0 => None,
            1 => Some("h"),
            2 => Some("b"),
            4 => Some("r"),
            _ => unreachable!(),
        }
    }
    pub fn css(&self) -> String {
        web_string(160, |dst| {
            k::web_styles_layout_css(self.0.rows, dst).unwrap()
        })
    }
}
pub(crate) fn local_insets(css: &mut String, selector: &str, selected: u32) {
    css.push_str(&web_string(512, |dst| {
        k::web_styles_local_insets(selector.as_bytes(), selected, dst).unwrap()
    }))
}

fn attempt(mut write: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    let mut dst = vec![0; 128];
    loop {
        let n = write(&mut dst);
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        if n < 0 {
            return None;
        }
        assert!(n as usize <= dst.len());
        dst.truncate(n as usize);
        return Some(String::from_utf8(dst).unwrap());
    }
}

pub(crate) fn declaration(
    style: &StyleProps,
    id: StyleId,
    plan: &crate::plan::Plan,
) -> Result<String, String> {
    let (kind, x, y) = match style.get(id) {
        RowValue::Vec2(v) => (2, f64::from(v.x).to_bits(), f64::from(v.y).to_bits()),
        RowValue::Number(n) => (1, n.to_bits(), 0),
        _ => (0, 0, 0),
    };
    let text = match disposition(id) {
        Disposition::Print(p) => value(style, id, p, plan)?,
        _ => String::new(),
    };
    let mut css = attempt(|dst| {
        k::web_styles_print(
            id as u32,
            style.mask.has(id),
            plan.facts.motion.enabled(),
            kind,
            x,
            y,
            text.as_bytes(),
            dst,
        )
        .unwrap()
    })
    .ok_or_else(|| unsupported(id))?;
    if id == StyleId::Transition {
        if let (Some(drags), RowValue::Transitions(v)) =
            (crate::height_drag::selected(plan), style.get(id))
        {
            drags.choice_declaration(v, &mut css)?
        }
    }
    Ok(css)
}
pub(crate) fn value(
    style: &StyleProps,
    id: StyleId,
    p: Printer,
    plan: &crate::plan::Plan,
) -> Result<String, String> {
    let present = style.mask.has(id);
    let (kind, bits, text) = if !present {
        (0, 0, String::new())
    } else if style.relative.get(id).is_some() {
        (0, 0, dependency_css(style, id, p, plan)?)
    } else {
        match style.get(id) {
            RowValue::Number(n) if p != Printer::FontStack => {
                let axis = match style.get(StyleId::RotateAxis) {
                    RowValue::RotateAxis(v) if id == StyleId::Rotate && v.is_3d() => {
                        v.css().to_string()
                    }
                    _ => String::new(),
                };
                (1, n.to_bits(), axis)
            }
            RowValue::Enum(word) => (2, 0, word.to_owned()),
            RowValue::CornerShape(shape) => (3, 0, shape.css().to_string()),
            _ => (0, 0, dependency_css(style, id, p, plan)?),
        }
    };
    attempt(|dst| {
        k::web_styles_value(
            id as u32,
            p as u32,
            present,
            kind,
            bits,
            text.as_bytes(),
            dst,
        )
        .unwrap()
    })
    .ok_or_else(|| {
        if kind == 3 {
            style_error(id, 2, &text)
        } else {
            style_error(id, 0, "")
        }
    })
}

pub(crate) fn font_faces(plan: &crate::plan::Plan) -> Result<String, String> {
    let mut css = String::new();
    for family in &plan.families {
        let name = plan.str(family.name);
        for face in family.faces.iter().map(|id| plan.face(id)) {
            let authored = plan.str(face.source);
            let path = authored.strip_prefix('/').unwrap_or(authored);
            let found = plan.facts.asset_urls.contains_key(path);
            let url = if found {
                crate::assets::url_for(plan, authored).to_string()
            } else {
                String::new()
            };
            let text = web_string(256, |dst| {
                k::web_styles_faces(
                    name.as_bytes(),
                    authored.as_bytes(),
                    url.as_bytes(),
                    found,
                    face.weight.into(),
                    face.weight_max.into(),
                    face.stretch_min.into(),
                    face.stretch_max.into(),
                    face.italic,
                    dst,
                )
                .unwrap()
            });
            if !found {
                return Err(text);
            }
            css.push_str(&text)
        }
    }
    Ok(css)
}

fn stack(plan: &crate::plan::Plan, handle: usize) -> Option<String> {
    let mut names = String::new();
    for (i, id) in plan.stacks.get(handle)?.members.iter().enumerate() {
        let m = plan.stack_member(id);
        let generic = m.kind != exact_plan::StackMemberKind::Family;
        let name = if generic {
            Some(m.kind.name())
        } else {
            m.family.map(|f| plan.str(plan.families[f.0 as usize].name))
        };
        names.push_str(&attempt(|dst| {
            k::web_styles_stack_member(
                i == 0,
                generic as u32,
                name.is_some(),
                name.unwrap_or("").as_bytes(),
                dst,
            )
            .unwrap()
        })?)
    }
    Some(names)
}

pub(crate) fn paired_value(value: RowValue<'_>) -> bool {
    use exact_kernel_style::{
        svg::{Paint, PaintFallback},
        ColorValue::LightDark,
    };
    let mut tags = Vec::new();
    match value {
        RowValue::ColorValue(color) => tags.push(matches!(color, LightDark(..)) as u8),
        RowValue::Paint(Paint::Color(c) | Paint::Url(_, PaintFallback::Color(c))) => {
            tags.push(matches!(c, LightDark(..)) as u8)
        }
        RowValue::BoxShadow(s) => tags.extend(
            s.shadows()
                .iter()
                .map(|v| matches!(v.color, LightDark(..)) as u8),
        ),
        RowValue::BackgroundImage(img) => tags.extend(img.layers().iter().flat_map(|l| {
            l.stops
                .iter()
                .map(|v| matches!(v.color, LightDark(..)) as u8)
        })),
        _ => (),
    }
    k::web_styles_paired(&tags).unwrap()
}

fn reads(id: StyleId, css: &str) -> ([u32; 2], String) {
    let mut facts = [0; 2];
    let mut name = vec![0; css.len() * 3];
    let mut blocks = vec![0; css.len()];
    let text = web_string(css.len() + 128, |dst| {
        k::web_styles_reads(
            id as u32,
            css.as_bytes(),
            &mut blocks,
            &mut name,
            dst,
            &mut facts,
        )
        .unwrap()
    });
    (facts, text)
}

pub(crate) fn reads_local_inset(css: &str) -> u32 {
    reads(StyleId::Width, css).0[0]
}
fn comparison_css(plan: &crate::plan::Plan, id: StyleId, css: String) -> Result<String, String> {
    let ([mask, flags], text) = reads(id, &css);
    if flags & 4 != 0 {
        return Err(text);
    }
    if flags & 2 != 0 {
        plan.facts.container_units.set(true);
    }
    let selected = &plan.facts.local_insets;
    selected.set(selected.get() | mask);
    Ok(text)
}
pub(crate) fn root_value(style: &StyleProps) -> bool {
    ROOT_HEIGHT_ROWS.iter().any(|&id| {
        let RowValue::Dimension(d) = style.get(id) else {
            return false;
        };
        let mut flags = 0;
        if let Dimension::Compare(c) = &d {
            let mut css = String::new();
            c.css(&mut css);
            flags = reads(id, &css).0[1];
        }
        k::web_styles_root(id as u32, d.has_percent(), flags).unwrap()
    })
}

fn style_error(id: StyleId, kind: u32, text: &str) -> String {
    web_string(96, |dst| {
        k::web_styles_error(id as u32, kind, text.as_bytes(), dst).unwrap()
    })
}
fn color_tag(color: exact_kernel_style::ColorValue) -> u8 {
    use exact_kernel_style::ColorValue::*;
    match color {
        Fixed(_) => 0,
        LightDark(..) => 1,
        Role(_) => 2,
        Platform(_) => 3,
        Wide(_) => 4,
        Moving(..) => 5,
        Profiled(_) => 6,
    }
}
