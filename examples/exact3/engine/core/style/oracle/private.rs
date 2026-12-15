use super::*;
use StylePropId as P;
use StyleValue as V;
pub(super) fn save(key: &str, values: Vec<u32>) {
    let raw: Vec<_> = values.into_iter().flat_map(u32::to_le_bytes).collect();
    std::fs::write(std::format!("{key}.bin"), raw).unwrap();
}
fn sides() {
    let mut cases = Vec::new();
    for kind in 0..6 {
        for w in [0f32, -0., 1., 3.5] {
            for presence in [0, 2, 18, 34, 32] {
                let mut s = ComputedStyle::default();
                s.text.presence = presence;
                s.border_style = [kind; 4];
                s.border_width = [w.to_bits(); 4];
                s.color = 0x112233ff;
                s.dark = 0x89abcdff;
                let p = s.border_paint();
                for i in 0..4 {
                    cases.extend([
                        s.painted_border()[i].to_bits(),
                        u32::from(p.roles >> i & 1),
                        p.colours[i].0,
                        p.colours[i].1,
                    ]);
                }
            }
        }
    }
    save("sides", cases);
}
fn selectors() {
    let mut data = Vec::new();
    let mut rules = Vec::new();
    for (flags, pair) in [
        (0, 0),
        (3, 0),
        (5, 0),
        (12, 0),
        (10, 0xdeadffff),
        (15, 0x10007),
        (9, 0x20007),
        (8, 0x30004),
    ] {
        let selector = Selector {
            hover: flags & 1 != 0,
            focus: flags & 2 != 0,
            last_child: flags & 4 != 0,
            attribute: (flags & 8 != 0).then_some((pair as u16, (pair >> 16) as u16)),
        };
        data.extend([flags, pair]);
        rules.push(StyleRule {
            selector,
            specificity: 0,
            order: 0,
            property: P::WIDTH,
            operand: StyleOperand::Value(V::Length(flags as i32)),
        });
    }
    let site = StyleSite::new(StyleIr::compile(&rules).unwrap());
    let mut state = SelectorState::default();
    for round in 0..8 {
        for (code, v) in [
            (65543, 1),
            (65540, 3),
            (65536, 0),
            (131071, 0xdead),
            (0, 1),
            (1, 1),
            (2, 1),
            (2, 1),
            (65543, 2),
            (65543, 2),
            (65543, 65536),
            (65536, 65536),
            (65536, 65536),
            (65545, round),
            (1, 65536),
            (0, 65536),
            (2, 65536),
            (65540, 65536),
            (131071, 65536),
        ] {
            let code = if round % 2 == 0 || code > 2 {
                code
            } else {
                2 - code
            };
            let input = match code {
                0 => Input::Hover,
                1 => Input::Focus,
                2 => Input::Last,
                _ => Input::Attribute(code as u16),
            };
            let changed = site
                .update(&mut state, input, (v != 65536).then_some(v as u16))
                .unwrap();
            let mask = rules.iter().enumerate().fold(0, |mask, (i, r)| {
                mask | ((state.matches(r.selector) as u32) << i)
            });
            data.extend([code, v, changed as u32, mask, state.attrs.len() as u32]);
            for &(k, v) in &state.attrs {
                data.push(k as u32 | (v as u32) << 16);
            }
        }
    }
    save("selectors", data);
}
fn inline() {
    let mut data = Vec::new();
    let mut state = InlineStyle::default();
    for i in 0..100u32 {
        let p = [52, 9, 2, 1, 49, 31, 50, 32768, 65535, 88, 0, 9, 2][i as usize % 13];
        let value = if i % 3 == 0 {
            None
        } else {
            Some(StyleOperand::binding(V::Length((i % 5) as i32), i % 4 != 3))
        };
        let result = state.set(P(p), value);
        let code = match result {
            Ok(v) => v as u32,
            Err(MalformedStyle) => 15,
            _ => unreachable!(),
        };
        data.extend([
            p.into(),
            (i % 3 == 0) as u32,
            if i % 4 == 3 { 11 } else { 0 },
            i % 5,
            code,
            state.0.len() as u32,
        ]);
        for &(k, v) in &state.0 {
            let (f, n) = match v {
                StyleOperand::Value(V::Length(n)) => (0, n),
                StyleOperand::Implied(V::Length(n)) => (11, n),
                _ => unreachable!(),
            };
            assert_eq!(state.get(P(k)), Some(v));
            data.extend([k.into(), f, n as u32]);
        }
    }
    save("inline", data);
}
pub fn collect() {
    subscribed();
    sides();
    selectors();
    inline();
    super::computed::collect();
}

fn subscribed() {
    use crate::layout_seam::LayoutKind;
    let mut last = super::computed::rule(2, V::Length(200));
    last.selector.last_child = true;
    let mut attr = super::computed::rule(2, V::Length(300));
    attr.order = 1;
    attr.selector.attribute = Some((7, 9));
    attr.selector.focus = true;
    let ir = StyleIr::compile(&[last, attr]).unwrap();
    let mut data = Vec::new();
    let bytes = ir.encode().unwrap();
    data.push(bytes.len() as u32);
    data.extend(bytes.into_iter().map(u32::from));
    let site = StyleSite::new(ir);
    let mut state = SelectorState::default();
    for (code, v) in [
        (2, 1),
        (2, 65536),
        (65543, 9),
        (1, 1),
        (65543, 10),
        (2, 1),
        (2, 1),
        (65543, 9),
        (1, 65536),
    ] {
        let change = match code {
            2 => site.last(&mut state, v != 65536),
            1 => site.event(&mut state, StateChange::Focus(v != 65536)),
            _ => site.event(&mut state, StateChange::Attribute(7, Some(v as u16))),
        }
        .unwrap();
        let style = site
            .compute(
                &state,
                &InlineStyle::default(),
                None,
                named::FontColumn::default(),
                LayoutKind::Text,
                BodyFont::default(),
                &TokenWork::default(),
                None,
                None,
            )
            .unwrap();
        data.extend([code, v, change as u32]);
        data.extend(super::k_values::words(style.height));
    }
    save("subscribed", data);
}
