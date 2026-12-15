use crate::plan::Plan;
use web_edits::*;

pub(crate) fn part_rule(plan: &Plan, name: &str, value: &str) -> Result<(), String> {
    use exact_motion::{Property, TimingFunction, TransitionProperty, Transitions};
    let id = web_edits_part(name.as_bytes()).unwrap();
    let parsed=match id {
        4..=6=>exact_kernel_style::style::BoxShadows::check(value).is_ok(),
        7=>Transitions::parse(value).is_ok_and(|t|matches!(t.0.as_slice(),[item] if item.property==TransitionProperty::Property(Property::BoxShadow) && matches!(item.timing,TimingFunction::Easing(_)))),
        _=>false,
    };
    let mut buf = vec![0; 2048 + 2 * value.len()];
    for i in 0.. {
        let n = web_part_rule(name.as_bytes(), value.as_bytes(), parsed, i, &mut buf).unwrap();
        if n == 0 {
            break;
        }
        if n == -3 {
            let len = web_edits_invalid(id, &mut buf).unwrap();
            return Err(String::from_utf8(buf[..len as usize].to_vec()).unwrap());
        }
        let css = String::from_utf8(buf[..usize::try_from(n).unwrap()].to_vec()).unwrap();
        plan.facts.part_rules.borrow_mut().insert(css);
    }
    Ok(())
}

pub(crate) fn surface_paint(
    plan: &Plan,
    census: &mut crate::census::Census,
    site: usize,
    binding: exact_plan::BindingsRow,
    property: &str,
    text: &str,
) -> Result<(), String> {
    let mut spans = [0; 4];
    let n = web_edits_components(property.as_bytes(), text.as_bytes(), &mut spans).unwrap();
    if n == -3 {
        return Err("scrollbar-color takes auto or a thumb color followed by a track color".into());
    }
    let tuples = crate::mode::control_tuples(plan, exact_plan::NodesId(site.try_into().unwrap()));
    let color = exact_plan::BindingsRow {
        kind: exact_plan::BindingKind::Style,
        id: exact_kernel_style::StyleId::TextColor as u16,
        ..binding
    };
    let mut css = [String::new(), String::new()];
    for i in 0..usize::try_from(n).unwrap() {
        let start = spans[i * 2] as usize;
        let part = &text[start..start + spans[i * 2 + 1] as usize];
        let (leaf, _) =
            crate::mode::leaf(plan, &color, &exact_plan::Value::str(part), &tuples, census)?;
        census.paired_paint |= leaf.paired;
        css[i] = leaf.text;
    }
    let mut dst = vec![0; 256 + 3 * property.len() + css[0].len() + css[1].len()];
    let count = web_surface_paint(
        site.try_into().unwrap(),
        property.as_bytes(),
        n as u32,
        css[0].as_bytes(),
        css[1].as_bytes(),
        &mut dst,
    )
    .unwrap();
    if count == -3 {
        return Err("expected a color declaration".into());
    }
    census
        .control_paint
        .entry(site)
        .or_default()
        .push_str(std::str::from_utf8(&dst[..usize::try_from(count).unwrap()]).unwrap());
    Ok(())
}
