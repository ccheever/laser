// Diagnostic only. Neither implementation nor adapter is changed.
use exact_kernel_style::{StyleId, StyleProps};
use exact_plan::{builder::PlanBuilder, Plan, Value};
use exact_plan_kernel_helpers::bridge::{set_plan_style, theme_table};

fn themed(name: &str) -> Plan {
    let mut b = PlanBuilder::new(0, 0);
    b.theme_entry(name, "", "#123456");
    b.finish().unwrap()
}

#[test]
fn allocation_reuse() {
    let templates = [themed("matrix.ink"), themed("matrix.mode")];
    let mut previous = None;
    let mut reused = 0;
    let mut stale = 0;
    let mut wrong = 0;
    let mut recovered = 0;
    let mut example = [None, None];
    let mut each = [0, 0];
    let mut held = None;
    for turn in 0..10_000 {
        // Change the first name half-way through the allocation sequence.
        let side = (turn + turn / 5000) % 2;
        let p = templates[side].clone();
        let identity = (
            p.theme.as_ptr() as usize,
            p.theme.len(),
            p.strings.identity(),
        );
        let key = p.str(p.theme[0].name);
        let table = theme_table(&p);
        if previous == Some(identity) {
            reused += 1;
        }
        if table[0].name.as_ref() != key {
            assert_eq!(held, Some(identity));
            stale += 1;
            let set = |plan: &Plan| {
                set_plan_style(
                    &mut StyleProps::default(),
                    StyleId::TextColor as u16,
                    &Value::from(key),
                    plan,
                )
            };
            if let Err(e) = set(&p) {
                wrong += 1;
                each[side] += 1;
                if example[side].is_none() {
                    example[side] = Some(format!(
                        "requested={key} cached={} error={e:?}",
                        table[0].name
                    ));
                }
                let clone = p.clone();
                assert_eq!(p, clone);
                assert_ne!(p.strings.identity(), clone.strings.identity());
                if set(&clone).is_ok() {
                    recovered += 1;
                }
            }
        }
        held = if table[0].name.as_ref() == key {
            Some(identity)
        } else {
            None
        };
        previous = Some(identity);
    }
    println!("plans=10000 reused={reused} stale={stale} wrong={wrong} fresh_clone_ok={recovered} per_name={each:?} examples={example:?}");
    assert_eq!(wrong, 0);
}
