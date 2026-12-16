use exact_kernel_style::{
    style::{probe_linear, profiled as p, wide as w},
    Color, ColorValue,
};
use w::{Colors, Settle};
// One independent process per operation. No previously cached calls.
fn main() {
    let name = std::env::args().nth(1).unwrap();
    let mut mark = w::WideMark::default();
    match name.as_str() {
        "ks_color_window" => {
            let text = "\u{2003}".repeat(349_526) + "red";
            println!("{:?}", Color::parse(&text))
        }
        "ks_color_parse" => println!("{:?}", Color::parse("red")),
        "ks_color_parse_hex" => println!("{:?}", Color::parse_hex("#0123")),
        "ks_color_from_linear_srgb" => println!("{:?}", probe_linear([0.125, 0.4, 0.25], 0.5)),
        "ks_colors_visit" => {
            mark.color(ColorValue::Wide(42));
            println!("{mark:?}")
        }
        "ks_visit_rows" => {
            exact_kernel_style::svg::Paint::Color(ColorValue::Wide(42)).colors(&mut mark);
            println!("{mark:?}");
        }
        "ks_wide_mark" => {
            mark.slot(23);
            println!("{mark:?}")
        }
        "ks_wide_slots" => {
            mark.slot(34);
            println!("{:?}", mark.slots())
        }
        "ks_wide_union" => {
            let mut m = w::WideMark::default();
            m.slot(72);
            mark.union(&m);
            println!("{mark:?}")
        }
        "ks_wide_message" => println!("{mark:?}"),
        "ks_wide_hold" => println!("{:?}", w::Holder::new()),
        "ks_wide_stale" => println!("{:?}", w::wide(65535)),
        "ks_visit_schema" => println!("{:?}", w::coloured().words),
        "ks_scope_open" | "ks_scope_close" | "ks_scope_current" | "ks_declare"
        | "ks_profile_parse" | "ks_profile_publish" | "ks_profile_read" => {
            let _guard = p::declarations([("--x", "first.icc", "relative")]);
            let Some(ColorValue::Profiled(id)) = p::parse_profiled("color(--x 0.25)") else {
                return;
            };
            println!("{:?}", p::profiled(id));
        }
        "ks_capture_add" | "ks_capture_get" | "ks_wide_fallback" | "ks_wide_appearance"
        | "ks_visit_settle" | "ks_wide_reference" | "ks_wide_status" | "ks_wide_room"
        | "ks_wide_publish" | "ks_wide_parse" | "ks_wide_next" => {
            let Some(mut c @ ColorValue::Wide(id)) = w::parse_wide("light-dark(red,lab(50 1 2))")
            else {
                return;
            };
            match name.as_str() {
                "ks_wide_appearance" => println!("{:?}", w::wide(id).unwrap().half(true)),
                "ks_wide_fallback" => println!("{:?}", w::wide(id).unwrap().fallback()),
                "ks_visit_settle" => {
                    c.settle();
                    println!("{c:?}")
                }
                "ks_capture_add" | "ks_capture_get" => {
                    println!("{:?}", w::Values::of([c, c]).get(id))
                }
                "ks_wide_status" => println!("{}", w::used()),
                _ => println!("{:?}", w::wide(id)),
            }
        }
        _ => panic!("no probe for {name}"),
    }
}
