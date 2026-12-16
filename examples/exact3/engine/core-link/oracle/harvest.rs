mod box_rows;
mod boxes;
mod dimensions;
mod dimension_rows;
mod terminal;
mod configure;
mod more;
mod targets;
mod manifest;
mod queries;
use exact_core_link as link;
use exact_plan::Plan;
use std::{env, fs, path::Path};

fn image(label: &str, p: &Plan) {
    let kinds: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    println!(
        "{}",
        serde_json::json!([
            "images",
            label,
            kinds,
            link::plan_uses_images(p),
            link::plan_uses_native_views(p),
            link::plan_uses_vectors(p)
        ])
    );
}

fn main() {
    dimensions::cases();
    boxes::cases();
    let root = env::var("RUST_TREE").unwrap();
    let root = Path::new(&root);
    let test =
        fs::read_to_string(root.join("engine/core-link/tests/colour_roles_admission.rs")).unwrap();
    for rel in test
        .lines()
        .filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix(".contract\","))
    {
        let path = format!("{rel}.contract");
        let plan = contract::compile_path(&root.join(&path)).unwrap();
        if let Ok(dir) = env::var("CL_PLANS") {
            fs::write(Path::new(&dir).join(path.replace('/', "_")), plan.encode()).unwrap();
        }
        image(&path, &plan);
    }
    let mut p = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    configure::cases();
    terminal::cases();
    more::cases();
    manifest::cases();
    targets::cases();
    queries::cases();
    queries::surfaces();
    bodies::cases();
    nodes::cases(root);
    cli::cases();
    math::cases();
    values::cases();
    tier::cases();
    capabilities::cases();
    links::cases(root);
    font::cases();
    for id in [
        65, 66, 67, 68, 69, 70, 71, 72, 73, 144, 145, 146, 191, 192, 193,
    ] {
        for kind in [
            exact_plan::BindingKind::Prop,
            exact_plan::BindingKind::Style,
        ] {
            p.bindings.to_mut()[0].kind = kind;
            p.bindings.to_mut()[0].id = id;
            features(&p);
        }
    }
    p.bindings.to_mut().clear();
    for n in [0, 7, 8, 9] {
        p.stacks.resize(
            n,
            exact_plan::StacksRow {
                members: Default::default(),
            },
        );
        features(&p);
    }
    p.stacks.clear();
    p.families.push(exact_plan::FamiliesRow {
        name: exact_plan::StrId(0),
        faces: Default::default(),
    });
    features(&p);
    p.families.clear();
    p.faces.push(exact_plan::FacesRow {
        source: exact_plan::StrId(0),
        weight: 400,
        weight_max: 700,
        stretch_min: 0,
        stretch_max: 100,
        italic: false,
    });
    features(&p);
    let mut row = p.nodes.iter().next().unwrap().clone();
    let mut seed = 0xc0de_u32;
    for i in 0..42 {
        let n = if i < 5 { i } else { i * 3 };
        let mut nodes = Vec::new();
        for j in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            row.node_type = match i {
                1 => 2,
                2 => 1 + 2 * j as u8,
                3 => j as u8,
                4 => 255,
                _ => (seed >> 16) as u8 % 38,
            };
            nodes.push(row.clone());
        }
        *p.nodes.to_mut() = nodes;
        image(&format!("seed-{i}"), &p);
    }
}

mod bodies;
mod capabilities;
mod cli;
mod font;
mod plain_font;
mod links;
mod math;
mod math_words;
mod nodes;
mod product;
mod projection;
mod tier;
mod shared_bindings;
mod values;
fn features(p: &Plan) {
    use projection::*;
    let ans = [
        link::plan_uses_paragraphs(p),
        link::plan_uses_color_scheme(p),
        link::plan_uses_accent_color(p),
        link::plan_uses_custom_fonts(p),
        link::plan_uses_font_typography(p),
        link::plan_uses_android_typography(p),
    ];
    println!(
        "{}",
        serde_json::json!([
            "features",
            kinds(p),
            parents(p),
            styles(p),
            p.faces.len(),
            p.families.len(),
            p.stacks.len(),
            ans
        ])
    );
}
