// Reference for the four phase-13 fixtures in shared/cli_result_test.lsrk.
// Compile against the unchanged exact-plan at the assigned Rust pin.
use exact_plan::{asm::Asm, builder::PlanBuilder};

fn main() {
    for kind in 0..4 {
        let mut builder = PlanBuilder::new(11, 97);
        builder.theme_entry("accent", "", "#fedcba");
        builder.query_param("q");
        let bodies = match kind {
            2 => 2,
            3 => 1,
            _ => 0,
        };
        for _ in 0..bodies {
            let mut body = Asm::new();
            body.bool(true);
            builder.code(body);
        }
        let mut plan = builder.finish().unwrap();
        if kind == 0 {
            plan.surface = "terminal".into();
        } else if kind == 1 {
            plan.surface = "gui".into();
        }
        print!("{kind}\t");
        for byte in plan.encode() {
            print!("{byte:02x}");
        }
        println!();
    }
}
