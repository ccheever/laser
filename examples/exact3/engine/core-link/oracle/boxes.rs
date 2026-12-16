use exact_kernel_style::{
    style::relative::Unit, StyleCodec, StyleId as K, StyleProps, StyleValue as S,
};
fn record(p: u16, k: K, patch: &StyleProps, s: &str) {
    let (row, word) = super::box_rows::box_row(p, k, patch);
    let answer = probes::probe_lower(p, k, patch, s);
    println!("{}", serde_json::json!(["box_lower", row, word, s, answer]));
}
pub fn cases() {
    for (k, p) in [
        (K::Width, 1),
        (K::Display, 6),
        (K::FlexDirection, 7),
        (K::RowGap, 24),
        (K::ColumnGap, 25),
        (K::BorderWidthTop, 36),
        (K::FlexGrow, 47),
        (K::Opacity, 64),
    ] {
        let mut patch = StyleProps::default();
        record(p, k, &patch, "");
        if p == 36 {
            for n in [15624., 15625., 20000., 33554430., 33554432., 33554436.] {
                patch.set_dynamic(k, &S::Number(n)).unwrap();
                record(p, k, &patch, "")
            }
        }
        for n in [0., 0.125, 1.1, 2., 33554432., -1.] {
            if patch.set_dynamic(k, &S::Number(n)).is_ok() {
                record(p, k, &patch, "")
            }
        }
        for s in [
            "flex",
            "block",
            "none",
            "grid",
            "row",
            "column",
            "auto",
            "min-content",
            "max-content",
            "1.1px",
            "50%",
            "calc(50% + 2px)",
            "calc(50% + 1.1px)",
            "10vw",
            "1.5em",
            "1rem",
            "env(safe-area-inset-top)",
            "min(10px, 50%)",
        ] {
            if patch.set_dynamic(k, &S::Text(s.into())).is_ok() {
                record(p, k, &patch, s)
            }
        }
        for (u, v) in [
            (Unit::Hairline, 1.),
            (Unit::Em, -1.),
            (Unit::Em, f32::MAX),
            (Unit::Em, f32::INFINITY),
            (Unit::Em, f32::MIN),
            (Unit::Em, f32::NEG_INFINITY),
            (Unit::Em, f32::NAN),
            (Unit::Rem, 1.),
        ] {
            patch.relative.put(k, Some((u, v)));
            record(p, k, &patch, "");
        }
    }
    let mut patch = StyleProps::default();
    patch.set_dynamic(K::Width, &S::Percent(12.5)).unwrap();
    for s in [
        "",
        "  -12.5%\t",
        "0%",
        "%",
        "1.123%",
        "0.12000%",
        "+1e2%",
        "-1e-2%",
        "1e99%",
        "bad%",
        "-21474836.47%",
        "-0.001%",
        "12px",
    ] {
        record(1, K::Width, &patch, s)
    }
}
