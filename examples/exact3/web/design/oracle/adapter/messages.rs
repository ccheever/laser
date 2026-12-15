fn message(status: i64, kind: u8, name: &str) -> String {
    let unit = ["color", "length", "number"][kind as usize];
    let reason = match status {
        -10 => "--in is for a numeric dial; omit the range".into(),
        -11 => "use --in low..high".into(),
        -12 => format!("supply a closed range of {unit} values, low first"),
        -13 => format!("supply a positive {unit} step"),
        -14 => {
            "the supplied range or step differs from the declared range; keep its bounds and step"
                .into()
        }
        -15 => "supply an authored value with --in".into(),
        -16 => "keep the declared step".into(),
        -17 => "the declaration moved; reopen before editing".into(),
        _ => panic!("unexpected range status {status}"),
    };
    format!("`{name}`: {reason}")
}
