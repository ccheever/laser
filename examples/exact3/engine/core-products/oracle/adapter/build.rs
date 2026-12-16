mod variant;
use std::{env, fs, path::PathBuf};
use variant::ffi;
mod cases {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-products/tests/support/selection_cases.rs"
    ));
}
fn word(index: u32, field: u32) -> String {
    let mut dst = [0; 128];
    let len = ffi::cp_fixture(index, field, &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for i in 0.. {
        let name = word(i, 0);
        if word(i, 1).is_empty() {
            break;
        }
        let source = word(i, 1);
        let plan = contract::compile(&fs::read_to_string(source).unwrap()).unwrap();
        fs::write(output.join(format!("{name}.plan")), plan.encode()).unwrap();
        fs::write(
            output.join(format!("{name}.links.rs")),
            exact_core_link::emit(&plan).unwrap(),
        )
        .unwrap();
    }
    for &(name, source, fragment, replacement) in cases::CASES {
        let without = variant::variant(source, fragment, replacement);
        for (suffix, input) in [("with", source), ("without", &without[..])] {
            let action = ffi::cp_edit(name.as_bytes(), suffix == "with").unwrap();
            let mut plan = if action == 1 {
                let dir = output.join("selection-theme");
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("app.contract"), input).unwrap();
                fs::write(dir.join("app.forma"), word(20, 0)).unwrap();
                contract::compile_path(&dir.join("app.contract"))
            } else {
                contract::compile(input)
            }
            .unwrap();
            if action == 2 || action == 5 {
                let mut b = exact_plan::builder::PlanBuilder::from_plan(plan);
                if action == 2 {
                    b.theme_entry(&word(21, 0), "", &word(21, 1));
                } else {
                    b.theme_token(&word(22, 0), "", &word(22, 1), 1, &[]);
                }
                plan = b.finish().unwrap();
            }
            if action == 3 || action == 4 {
                if action == 4 {
                    let at = plan.strings.iter().position(|s| s == word(23, 0)).unwrap();
                    plan.strings.set(at, &word(23, 1));
                }
                for binding in plan.bindings.to_mut().iter_mut() {
                    if binding.id == exact_schema::StyleId::MarginLeft as u16
                        && binding.kind == exact_plan::BindingKind::Style
                    {
                        binding.written = false;
                    }
                }
            }
            fs::write(
                output.join(format!("{name}.{suffix}.rs")),
                exact_core_link::emit(&plan).unwrap(),
            )
            .unwrap();
            if suffix == "with" {
                fs::write(output.join(format!("{name}.plan")), plan.encode()).unwrap();
            }
        }
    }
}
