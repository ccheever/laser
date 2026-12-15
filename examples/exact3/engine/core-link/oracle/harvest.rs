use exact_core_link as link;
use exact_plan::Plan;
use std::{env,fs,path::Path};

fn image(label: &str,p: &Plan) {
    let kinds: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    println!("{}",serde_json::json!(["images",label,kinds,link::plan_uses_images(p)]));
}

fn main() {
    let root = env::var("RUST_TREE").unwrap();
    let root = Path::new(&root);
    let test = fs::read_to_string(root.join("engine/core-link/tests/colour_roles_admission.rs")).unwrap();
    for rel in test.lines().filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix(".contract\",")) {
        let path = format!("{rel}.contract");
        let plan = contract::compile_path(&root.join(&path)).unwrap();
        if let Ok(dir)=env::var("CL_PLANS") {
            fs::write(Path::new(&dir).join(path.replace('/',"_")),plan.encode()).unwrap();
        }
        image(&path, &plan);
    }
    let mut p = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    let mut row = p.nodes.iter().next().unwrap().clone();
    let mut seed = 0xc0de_u32;
    for i in 0..42 {
        let n = if i < 5 { i } else { i*3 };
        let mut nodes = Vec::new();
        for j in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            row.node_type = match i {
                1 => 2,
                2 => 1 + 2*j as u8,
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
