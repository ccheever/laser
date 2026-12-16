#[cfg(not(adapted))]
use exact_session::edit::restored_token_value;
#[cfg(adapted)]
include!("restore_adapter.rs");

fn restore_cases() {
    let source = include_str!("dials-influence.forma");
    for (design, names) in [
        (
            source,
            &[
                "hue",
                "hued",
                "shadow",
                "accent",
                "missing",
                "dial:accent",
                "token:accent",
                "dial:hue",
                "token:hued",
            ][..],
        ),
        (
            "forma t\r\n\r\ntheme\r\n  ink = #ffffff  scheme=fixed\r\n",
            &["ink", "token:ink", "dial:ink"],
        ),
        (
            "forma t\ntheme\n  ink: color = #ffffff\n  gap: length = 2.5rem\n",
            &["ink", "gap", "token:gap", "InK"],
        ),
        (
            "forma t\ntheme\n  -exact-label = #101010\n",
            &[
                "label",
                "Label",
                "-exact-label",
                "-exact-Label",
                "token:label",
            ],
        ),
        (
            "forma t\ndials\n  ink: color = #FF00FF\ntheme\n  ink = #ff0000\n",
            &["ink", "dial:ink", "token:ink"],
        ),
        (
            "forma t\ntheme\n  ink = #fff\n  ink = #000\n",
            &["ink", "token:ink"],
        ),
        ("forma t\ntheme\n  ink =\n", &["ink"]),
        (
            "forma t\ntheme\n  CanvasText = #112233\n",
            &[
                "CanvasText",
                "canvastext",
                "-exact-CanvasText",
                "token:CanvasText",
            ],
        ),
        (
            "forma t\ntheme\n  -exact-CanvasText = #445566\n",
            &[
                "CanvasText",
                "canvastext",
                "-exact-CanvasText",
                "token:-exact-CanvasText",
            ],
        ),
        ("", &["", "ink"]),
        ("bad header\ntheme\n  ink = #fff\n", &["ink"]),
    ] {
        for name in names {
            let got = restored_token_value(design, name);
            println!("{}", serde_json::json!(["restore", design, name, got]));
        }
    }
}
