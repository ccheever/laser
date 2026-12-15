// The probe prints observations using std. The modules retain the
// no_std prelude and compile under exact_core_no_std on both sides.
extern crate std;
fn main() {
    use crate::native_tables as t;
    use exact_plan::{
        asm::Asm, builder::PlanBuilder, ActionsId, BindingKind, BindingsRow, EventKind,
    };
    let mut b = PlanBuilder::new(0, 0);
    let mut asm = Asm::new();
    asm.str(b.str("540deg"));
    let rotation = BindingsRow {
        kind: BindingKind::Style,
        id: 62,
        expr: b.code(asm),
        written: true,
    };
    b.node(
        0,
        None,
        None,
        0,
        &[rotation],
        &[(EventKind::Pan, ActionsId(0), &[][..])],
        None,
    );
    let p = b.plan();
    let mute = std::env::args().nth(1).unwrap_or_default();
    macro_rules! observe {
        ($name:literal,$expr:expr) => {{
            #[cfg(probe_adapter)]
            let before = HITS.load(core::sync::atomic::Ordering::Relaxed);
            let result = if mute == $name {
                255
            } else {
                let v = $expr;
                #[cfg(probe_adapter)]
                assert!(HITS.load(core::sync::atomic::Ordering::Relaxed) > before);
                v
            };
            std::println!("{} {}", $name, result);
        }};
    }
    observe!("handlers", t::handlers(p));
    observe!("host", t::selection(p));
    observe!("native", t::selection_for_native(p, true));
    observe!("no_scene", t::selection_for_native(p, false));
}
