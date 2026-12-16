// Diagnostic only. Same token and two values as the seeded paint test.
use exact_kernel_style::{StyleId, StyleProps};
use exact_plan::{builder::PlanBuilder, Plan, Value};
use exact_plan_kernel_helpers::bridge::{set_plan_style, theme_table};

const TOKEN: &str = "paint.corpus-probe";
const COLORS: [&str; 2] = ["#225588", "#a33528"];

fn patch(plan: &Plan) -> StyleProps {
    let mut out = StyleProps::default();
    set_plan_style(
        &mut out,
        StyleId::TextColor as u16,
        &Value::from(TOKEN),
        plan,
    )
    .unwrap();
    out
}

#[test]
fn paint_reuse() {
    let plans = COLORS.map(|value| {
        let mut b = PlanBuilder::new(0, 0);
        b.theme_entry(TOKEN, "", value);
        b.finish().unwrap()
    });
    let reference = plans.each_ref().map(patch);
    assert_ne!(reference[0], reference[1]);
    let mut previous = None;
    let mut wrong = [0, 0];
    let mut recovered = 0;
    for turn in 0..10_000 {
        let side = (turn + turn / 5000) % 2;
        let plan = plans[side].clone();
        let identity = (
            plan.theme.as_ptr() as usize,
            plan.theme.len(),
            plan.strings.identity(),
        );
        assert_eq!(plan.str(plan.theme[0].value), COLORS[side]);
        let style = patch(&plan);
        if style == reference[side] {
            previous = Some(identity);
        } else {
            assert_eq!(previous, Some(identity));
            assert_eq!(style, reference[1 - side]);
            assert_eq!(theme_table(&plan)[0].value.as_ref(), COLORS[1 - side]);
            wrong[side] += 1;
            let fresh = plan.clone();
            assert_eq!(fresh, plan);
            assert_eq!(patch(&fresh), reference[side]);
            recovered += 1;
            previous = None;
        }
    }
    println!("plans=10000 wrong={wrong:?} fresh_clone_ok={recovered}");
    assert_eq!(wrong, [0, 0]);
}
