// Typed decoding from the motion group adapter. K owns parsing and validation.
fn timing(r: &[f64]) -> TimingFunction {
    use exact_motion::{Easing, LinearStop, StepPosition};
    use Easing::*;
    TimingFunction::Easing(match r[3] as u32 {
        0 => Linear,
        1 => Ease,
        2 => EaseIn,
        3 => EaseOut,
        4 => EaseInOut,
        5 => CubicBezier {
            x1: r[6],
            y1: r[7],
            x2: r[8],
            y2: r[9],
        },
        6 => Steps {
            count: r[4] as u16,
            position: StepPosition::ALL[r[5] as usize],
        },
        7 => PiecewiseLinear(
            r[11..11 + 2 * r[10] as usize]
                .chunks_exact(2)
                .map(|pair| LinearStop {
                    input: pair[0],
                    output: pair[1],
                })
                .collect(),
        ),
        8 => {
            return TimingFunction::Spring(SpringConfig {
                stiffness: r[6],
                damping: r[7],
                mass: r[8],
            })
        }
        _ => unreachable!(),
    })
}

fn parse_transition(text: &str) -> Result<Transitions, String> {
    use crate::windows_k as k;
    let mut data = vec![0.; 99 + 2 * text.len()];
    let mut meta = [0; 4];
    let code = k::motion_transitions_parse(text.as_bytes(), &mut data, &mut meta).unwrap();
    k::observed("parse");
    if code != 0 {
        let word = &text.as_bytes()[meta[0] as usize..(meta[0] + meta[1]) as usize];
        return Err(k::bytes("parse_error", |dst| {
            k::web_height_parse_error(code, word, dst).unwrap()
        }));
    }
    Ok(decode_transitions(&data[..meta[3] as usize]))
}
fn decode_transitions(mut rows:&[f64])->Transitions {
    let mut choices = Vec::new();
    while !rows.is_empty() {
        let property = match rows[0] as usize {
            30 => TransitionProperty::BorderColor,
            29 => TransitionProperty::All,
            28 => TransitionProperty::Property(Property::D),
            27 => TransitionProperty::Property(Property::Layout),
            n => TransitionProperty::Property(Property::ALL[n]),
        };
        choices.push(exact_motion::Transition {
            property,
            duration: rows[1],
            delay: rows[2],
            timing: timing(rows),
        });
        rows = &rows[11 + 2 * rows[10] as usize..];
    }
    Transitions(choices)
}

fn selector(property: TransitionProperty) -> u32 {
    match property {
        TransitionProperty::Property(p) => p as u32,
        TransitionProperty::All => 29,
        TransitionProperty::BorderColor => 30,
    }
}
fn printed(property: TransitionProperty) -> bool {
    crate::projection::styles::STYLES
        .iter()
        .any(|&(_, css, _)| css == property.css_name())
}
fn css_property(property: TransitionProperty) -> Result<&'static str, String> {
    let name = property.css_name();
    match crate::windows_k::web_height_property(selector(property), printed(property)).unwrap() {
        1 => Ok(name),
        2 => Ok(crate::projection::styles::css_name(StyleId::TintColor)),
        _ => Err(format!(
            "property {name:?} needs a single projected animatable CSS property"
        )),
    }
}
fn validate(plan: &Plan, target: NodesId, choices: &[Transitions]) -> Result<(), Refusal> {
    use crate::windows_k as k;
    let node = plan.node(target);
    let height = crate::mode::style(plan, &node, StyleId::Height);
    let written = height.as_ref().is_some_and(|b| b.written);
    let numeric = written
        && height.is_some_and(|b| crate::bindings::stops::binds_numeric_state(plan, b.expr));
    let mut rows = Vec::new();
    for row in choices.iter().flat_map(|t| &t.0) {
        rows.extend([selector(row.property) as u64, printed(row.property) as u64]);
        match row.timing {
            TimingFunction::Spring(c) => rows.extend([
                1,
                c.stiffness.to_bits(),
                c.damping.to_bits(),
                c.mass.to_bits(),
            ]),
            _ => rows.extend([0; 4]),
        }
    }
    let error = k::web_height_validate(written, numeric, &rows).unwrap();
    k::observed("validate");
    if error == 0 {
        return Ok(());
    }
    let detail = if error == 9 {
        ""
    } else {
        choices
            .iter()
            .flat_map(|t| &t.0)
            .nth((error >> 32) as usize)
            .unwrap()
            .property
            .css_name()
    };
    Err((
        target,
        k::bytes("drag_error", |dst| {
            k::web_height_message(error as u32, detail.as_bytes(), dst).unwrap()
        }),
    ))
}
