use exact_core_plan::{
    paint::{PaintInputs, Tint, VectorColor},
    Site, StyleColumn,
};
use exact_scene::{ColourRoles, Kind, Side, Sides};
use serde_json::json;

fn main() {
    assert_eq!(exact_core_engine::inset_rgba(0, true), 0x54545400);
    for props in [
        "",
        "color=\"#f00\"",
        "color=\"light-dark(#00ff11, #0011ff)\"",
        "color=\"CanvasText\"",
        "color=\"-exact-system-gray\"",
    ] {
        let p = contract::compile(&format!(
            "component App:\n  view:\n    view width=20 height=20 {props}\n"
        ))
        .unwrap();
        let s = exact_core_link::boot(&p, 7, Default::default(), StyleColumn::Web).unwrap();
        let core = s.style_reader();
        let site = Site::with_styles(&p, exact_plan::NodesId(0), None, None);
        let row = core.reader().node_at(0).unwrap();
        let [mode, light, dark] = row.layout.map_or([0; 3], |l| {
            [
                l.text.colour() as u32
                    | ((l.text.role_ink() as u32) << 1)
                    | ((l.text.paired_ink() as u32) << 2),
                l.color,
                l.dark,
            ]
        });
        let scene = !cfg!(exact_no_scene_colours);
        for tint in [
            Tint::Current,
            Tint::Pair([0xf011ff, 0x412]),
            Tint::Role(2),
            Tint::Role(44),
            Tint::Role(45),
        ] {
            let triple = match tint {
                Tint::Current => [0, 0, 0],
                Tint::Pair([a, b]) => [1, a, b],
                Tint::Role(id) => [2, id.into(), 0],
            };
            let mut sides = Sides::default();
            let result = border::image_tint(&mut sides, 7, &row, tint);
            let role = ColourRoles::of(&sides).get(&7).map(|(r, _)| r.tint as u32);
            let (status, words) = match result {
                Ok(pair) => (
                    u32::from(role.is_some()),
                    [pair[0], pair[1], role.unwrap_or(0)],
                ),
                Err(e) if e == "raster tint needs a scene colour role" => (2, [0; 3]),
                Err(e) if e == "unknown raster tint role" => {
                    assert!(role.is_some());
                    (4, [0, 0, triple[1]])
                }
                Err(e) => {
                    let id = e
                        .strip_prefix("raster tint requires colour role ")
                        .unwrap()
                        .parse()
                        .unwrap();
                    (3, [0, 0, id])
                }
            };
            println!(
                "{}",
                json!(["tint", scene, triple, [mode, light, dark], status, words])
            );
        }
        if !scene {
            continue;
        }
        let choices = [
            (None, [0, 0, 0]),
            (Some(VectorColor::None), [1, 0, 0]),
            (Some(VectorColor::Current), [2, 0, 0]),
            (Some(VectorColor::Pair([124, 456])), [3, 124, 456]),
            (Some(VectorColor::Role(2)), [4, 2, 0]),
            (Some(VectorColor::Role(13)), [4, 13, 0]),
            (Some(VectorColor::Role(12)), [4, 12, 0]),
        ];
        for (i, (fill, a)) in choices.iter().copied().enumerate() {
            for j in [0, 1, 3, 6] {
                let (stroke, b) = choices[(i + j) % choices.len()];
                let selected = PaintInputs {
                    fill,
                    stroke,
                    ..Default::default()
                };
                let input = [
                    0,
                    site.declaration,
                    1,
                    mode,
                    light,
                    dark,
                    a[0],
                    a[1],
                    a[2],
                    b[0],
                    b[1],
                    b[2],
                ];
                let result = border::resolve_vector_paint(
                    Kind::SvgPart,
                    site,
                    &row,
                    Some(&selected),
                    &core,
                    |_| None,
                );
                let mut dst = [0; 11];
                let status = match result {
                    Ok(v) => {
                        dst = [
                            0,
                            v.site,
                            v.current.0,
                            v.current.1,
                            v.current.2,
                            v.fill.0,
                            v.fill.1,
                            v.fill.2,
                            v.stroke.0,
                            v.stroke.1,
                            v.stroke.2,
                        ];
                        0
                    }
                    Err(e) => {
                        assert_eq!(e, "vector paint needs sRGB or light-dark colours; replace the platform or wide-gamut colour");
                        1
                    }
                };
                println!("{}", json!(["vector", input, status, dst]));
            }
        }
    }
    if !cfg!(exact_no_scene_colours) {
        for name in ["background-color", "color", "border-color"] {
            for colour in ["color(display-p3 1 0 0)", " color(srgb 1 0 0)", "#fff"] {
                let p = contract::compile(&format!(
                    "component App:\n  view:\n    view {name}=\"{colour}\"\n"
                ))
                .unwrap();
                let result = border::unsupported_colours(&p);
                let bindings: Vec<_> = p
                    .nodes
                    .iter()
                    .flat_map(|node| node.bindings.iter())
                    .map(|slot| {
                        let b = p.binding(slot);
                        let code = p.read_code(p.code(b.expr)).0;
                        let raw = if let [2, a, b, c, d, 40] = code {
                            p.str(exact_plan::StrId(u32::from_le_bytes([*a, *b, *c, *d])))
                        } else {
                            ""
                        };
                        json!([b.kind == exact_plan::BindingKind::Style, b.id, code, raw])
                    })
                    .collect();
                println!("{}", json!(["unsupported", bindings, result]));
            }
        }
    }
}
