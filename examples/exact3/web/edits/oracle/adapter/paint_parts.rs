use crate::plan::Plan;
use web_edits::*;
include!("shadow.rs");

pub(crate) fn part_rule(plan: &Plan, name: &str, value: &str) -> Result<(), String> {
    let id = web_edits_part(name.as_bytes()).unwrap();
    let parsed = web_edits_needs_shadow(name.as_bytes()).unwrap() && shadow_colors(value);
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
    let mut state = [0; 8];
    state[3] = census.paired_paint as u32;
    let mut tuples = None;
    let mut css = [String::new(), String::new()];
    let mut completed = 0;
    let mut paired = false;
    loop {
        let op = web_edits_surface_step(
            property.as_bytes(),
            text.as_bytes(),
            css[completed].as_bytes(),
            paired,
            &mut state,
        )
        .unwrap();
        census.paired_paint = state[3] != 0;
        match op {
            0 => break,
            1 => {
                tuples = Some(crate::mode::control_tuples(
                    plan,
                    exact_plan::NodesId(site.try_into().unwrap()),
                ))
            }
            2 => {
                let i = state[2] as usize;
                let start = state[4 + 2 * i] as usize;
                let part = &text[start..start + state[5 + 2 * i] as usize];
                let row = exact_plan::BindingsRow {
                    kind: exact_plan::BindingKind::Style,
                    id: exact_kernel_style::StyleId::TextColor as u16,
                    ..binding
                };
                let (leaf, _) = crate::mode::leaf(
                    plan,
                    &row,
                    &exact_plan::Value::str(part),
                    tuples.as_ref().unwrap(),
                    census,
                )?;
                completed = i;
                css[i] = leaf.text;
                paired = leaf.paired;
            }
            _ => {
                let mut buf = [0; 96];
                let n = web_edits_surface_error(op, &mut buf).unwrap();
                return Err(
                    String::from_utf8(buf[..usize::try_from(n).unwrap()].to_vec()).unwrap(),
                );
            }
        }
    }
    let mut dst = vec![0; 256 + 3 * property.len() + css[0].len() + css[1].len()];
    let count = web_surface_paint(
        site.try_into().unwrap(),
        property.as_bytes(),
        state[1],
        css[0].as_bytes(),
        css[1].as_bytes(),
        &mut dst,
    )
    .unwrap();
    census
        .control_paint
        .entry(site)
        .or_default()
        .push_str(std::str::from_utf8(&dst[..usize::try_from(count).unwrap()]).unwrap());
    Ok(())
}
