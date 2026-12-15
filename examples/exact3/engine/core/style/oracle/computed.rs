use super::k_values::words;
use super::*;
use crate::layout_seam::{FontCalculation, LayoutKind as K};
use StylePropId as P;
use StyleValue as V;
fn project(s: &ComputedStyle, out: &mut Vec<u32>) {
    let t = s.text;
    out.extend([
        s.font_size as u32,
        t.precise_size,
        s.inherits.into(),
        t.presence.into(),
        t.weight.into(),
        t.start.weight.into(),
        t.start.weight_said as u32,
        t.start.leading,
        t.start.leading_kind as u32,
        t.alignment.into(),
        t.face.family.into(),
        t.face.slant.into(),
        t.face.numeric.into(),
        s.color,
        s.dark,
        s.direction as u32,
        s.appearance.into(),
        s.opacity_u8.into(),
        s.named as u32,
        s.inset_hidden as u32,
        s.written as u32,
        (s.written >> 32) as u32,
    ]);
    for p in 1usize..=52 {
        let v = match p {
            1 => s.width,
            2 => s.height,
            6 => V::Display(s.display),
            7 => V::FlexDirection(s.flex_direction),
            8 => V::Align(s.align),
            11 => s.border,
            12 => V::Keyword(s.border_box.into()),
            13 => V::Factor(s.shrink_bits),
            14 => V::Keyword(s.position.into()),
            19..=22 => s.insets[p - 19],
            23 => V::Keyword(s.wrap.into()),
            24..=25 => s.gap[p - 24],
            26 => V::Keyword(s.justify),
            27 => V::Keyword(s.align_content),
            28..=31 => s.padding[p - 28],
            32..=35 => s.limits[(p - 32) / 2][(p - 32) % 2],
            36..=39 => V::Factor(s.border_width[p - 36]),
            40..=43 => V::Keyword(s.border_style[p - 40].into()),
            44 => V::Keyword(s.align_self),
            45..=46 => V::Keyword(s.overflow[p - 45]),
            47 => V::Factor(s.grow_bits),
            48 => s.flex_basis,
            49..=52 => s.margin[p - 49],
            _ => {
                out.extend([0; 4]);
                continue;
            }
        };
        out.extend(words(v));
    }
    out.push(s.tokens.len() as u32);
    for &(k, v) in &s.tokens {
        out.push(k.into());
        out.extend(v.map_or([0; 4], words));
    }
}
fn math(id: u32, _: [f32; 2], _: f32, _: f32) -> Option<FontCalculation> {
    match id {
        1 => Some(FontCalculation {
            points: 17.125,
            reads_parent: true,
            reads_root: true,
            reads_viewport: false,
        }),
        2 => Some(FontCalculation {
            points: 22.,
            reads_parent: false,
            reads_root: false,
            reads_viewport: true,
        }),
        _ => None,
    }
}
pub(super) fn rule(p: u16, v: V) -> StyleRule {
    StyleRule {
        selector: Selector::default(),
        specificity: 1,
        order: 0,
        property: P(p),
        operand: StyleOperand::Value(v),
    }
}
fn emit(
    data: &mut Vec<u32>,
    r: Vec<StyleRule>,
    live: Option<(u16, V)>,
    k: K,
    scale: f32,
    link: u32,
    safe: bool,
    parent: Option<&ComputedStyle>,
) -> Option<ComputedStyle> {
    let ir = StyleIr::compile(&r).unwrap();
    let mut inline = InlineStyle::default();
    let mut decl = Vec::new();
    if let Some((id, v)) = live {
        inline.set(P(id), Some(StyleOperand::Value(v))).unwrap();
        decl.push(rule(id, v));
    }
    for bytes in [
        ir.encode().unwrap(),
        StyleIr::compile(&decl).unwrap().encode().unwrap(),
    ] {
        data.push(bytes.len() as u32);
        data.extend(bytes.into_iter().map(u32::from));
    }
    let body = BodyFont::from_points(15.875).unwrap();
    let mut session = crate::CoreSession::new(1);
    let edges = [64, 33, 1, 100];
    let column = named::FontColumn::from_index(1)
        .unwrap()
        .with_named(match link {
            7 => Some(named::WITH_LENGTHS),
            4 => Some(named::BODY_READERS),
            _ => None,
        });
    data.extend([
        1,
        link,
        body.0.units as u32,
        body.0.precise,
        scale.to_bits(),
        k as u32,
        safe as u32,
        64,
        33,
        1,
        100,
        cfg!(exact_typography) as u32,
        1,
        17.125f32.to_bits(),
        33,
        2,
        22f32.to_bits(),
        16,
    ]);
    if safe {
        crate::layout_seam::enable_insets(&mut session, edges);
        session.link_font_calculations(math, [400., 600.]);
    }
    let site = StyleSite::new(ir);
    let style = site.compute(
        &SelectorState::default(),
        &inline,
        parent,
        column,
        k,
        body,
        &TokenWork::default(),
        crate::layout_seam::sample(&session),
        BorderGrid::new(scale),
    );
    let code = match &style {
        Ok(_) => 0,
        Err(CoreFault::LayoutRefused(crate::layout_seam::LayoutRefusalKey::FontRange)) => 34,
        Err(CoreFault::InvalidPlan) => 13,
        Err(MalformedStyle) => 15,
        Err(CoreFault::IntegerOverflow) => 16,
        _ => unreachable!(),
    };
    data.push(code);
    if let Ok(ref s) = style {
        project(s, data);
        let before = parent.unwrap_or(s);
        data.extend([
            s.inherited_changes(before).into(),
            s.layout_equal(before) as u32,
            s.text.flags().into(),
            s.text.alignment(s.direction),
            s.text.scene_weight(false).into(),
            s.text.scene_weight(true).into(),
            s.snap().into(),
            s.grid_rem().to_bits(),
            s.interactive().map_or(2, u32::from),
        ]);
        data.extend(s.window_inset_padding().map(|n| n as u32));
    }
    style.ok()
}
pub fn collect() {
    let mut d = Vec::new();
    let mut source = alloc::vec![
        rule(3, V::ColorPair([0x1234, 0xabcd])),
        rule(4, V::NamedFont(1)),
        rule(5, V::Direction(Direction::Rtl)),
        rule(15, V::Keyword(1)),
        rule(16, V::Keyword(700)),
        rule(18, V::Keyword(1)),
        rule(53, V::Factor(1.2f32.to_bits())),
        rule(54, V::Keyword(1)),
        rule(55, V::Keyword(1)),
        rule(56, V::Keyword(17)),
        rule(58, V::Em(0.5f32.to_bits())),
        rule(63, V::Keyword(0)),
        rule(32768, V::Length(456)),
        rule(32770, V::Length(222))
    ];
    source.push(rule(
        28,
        V::Inset(InsetLength {
            edge: 0,
            adjustment: -1,
        }),
    ));
    let parent = emit(&mut d, source, None, K::Container, 3., 7, true, None).unwrap();
    let mut complex = alloc::vec![
        rule(1, V::Length(55)),
        rule(9, V::Length(6)),
        rule(10, V::Length(7)),
        rule(24, V::Rem(0.5f32.to_bits())),
        rule(
            28,
            V::Inset(InsetLength {
                edge: 0,
                adjustment: -3
            })
        ),
        rule(
            49,
            V::Inset(InsetLength {
                edge: 2,
                adjustment: -12
            })
        ),
        rule(
            30,
            V::Inset(InsetLength {
                edge: 1,
                adjustment: -99
            })
        ),
        rule(4, V::CappedFont(0, 12f32.to_bits())),
        rule(31, V::Em(0.25f32.to_bits())),
        rule(32, V::LengthRamp(2)),
        rule(57, V::GridColumns(2)),
        rule(58, V::Em((-0.125f32).to_bits())),
        rule(64, V::Factor(0.5f32.to_bits())),
        rule(3, V::ColorRole(3)),
        rule(16, V::HeadingWeight),
        rule(32770, V::Length(123))
    ];
    for (p, t) in [(2, 0), (19, 2), (20, 1)] {
        let mut r = rule(p, V::Auto);
        r.operand = StyleOperand::Var {
            token: t,
            fallback: Some(V::Length(99)),
        };
        complex.push(r);
    }
    let mut implied = rule(5, V::Direction(Direction::Ltr));
    implied.operand = StyleOperand::Implied(V::Direction(Direction::Ltr));
    complex.push(implied);
    let mut skipped = rule(2, V::Auto);
    skipped.selector.hover = true;
    complex.push(skipped);
    emit(
        &mut d,
        complex,
        Some((1, V::Length(77))),
        K::Field,
        2.,
        7,
        true,
        Some(&parent),
    );
    for k in [K::Button, K::Text, K::Metadata, K::TextArea] {
        emit(&mut d, Vec::new(), None, k, 0., 0, true, Some(&parent));
    }
    for (id, v) in [
        (4, V::Factor(1.5f32.to_bits())),
        (4, V::Percent(-12)),
        (
            4,
            V::Calc(CalcExpr {
                length: -2,
                basis_points: 1234,
            }),
        ),
        (4, V::Points(15.777f32.to_bits())),
        (4, V::Length(-1)),
        (4, V::Math(2)),
        (53, V::Math(1)),
        (53, V::Math(3)),
        (19, V::Length(i32::MIN)),
        (2, V::Em(f32::MAX.to_bits())),
        (
            28,
            V::Inset(InsetLength {
                edge: 0,
                adjustment: i32::MAX,
            }),
        ),
        (17, V::Keyword(2)),
    ] {
        emit(
            &mut d,
            alloc::vec![rule(id, v)],
            None,
            K::Field,
            3.,
            7,
            true,
            Some(&parent),
        );
    }
    for (id, v) in [
        (4, V::NamedFont(0)),
        (2, V::LengthRamp(0)),
        (
            19,
            V::Inset(InsetLength {
                edge: 0,
                adjustment: 0,
            }),
        ),
        (4, V::Math(3)),
    ] {
        emit(
            &mut d,
            alloc::vec![rule(id, v)],
            None,
            K::Text,
            3.,
            4,
            false,
            Some(&parent),
        );
    }
    for (p, v) in [
        (65, V::Keyword(4)),
        (66, V::Keyword(8)),
        (15, V::Keyword(6)),
        (3, V::Color(0x15)),
        (63, V::Keyword(1)),
        (62, V::Keyword(2)),
        (32770, V::Length(111)),
    ] {
        emit(
            &mut d,
            alloc::vec![rule(p, v)],
            None,
            K::Text,
            3.,
            7,
            true,
            Some(&parent),
        );
    }
    super::private::save("sample_styles", d.clone());
    for grid in [3., 2., 1., 0., f32::NAN, f32::INFINITY] {
        let r = alloc::vec![
            rule(40, V::Keyword(2)),
            rule(36, V::Hairline),
            rule(41, V::Keyword(2)),
            rule(37, V::Factor(1f32.to_bits())),
            rule(42, V::Keyword(2)),
            rule(38, V::Factor(0.333f32.to_bits())),
            rule(43, V::Keyword(1)),
            rule(39, V::Hairline)
        ];
        for v in [None, None, Some(0f32), Some(1.), None] {
            emit(
                &mut d,
                r.clone(),
                v.map(|n| (36, V::Factor(n.to_bits()))),
                K::Container,
                grid,
                7,
                true,
                Some(&parent),
            );
        }
    }
    for (p, v) in admitted::layout_values() {
        emit(
            &mut d,
            alloc::vec![rule(p.0, v)],
            None,
            K::Container,
            0.,
            7,
            false,
            Some(&parent),
        );
    }
    super::private::save("computed", d);
}
