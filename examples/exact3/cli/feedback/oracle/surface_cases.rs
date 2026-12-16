mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "adapted.rs"]
mod adapted;
#[path = "surface.rs"]
mod original;
use std::path::Path;

fn main() {
    let root = Path::new("project");
    if let Some(name) = std::env::args().nth(1) {
        let mut total = 0;
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            macro_rules! call {
                ($provider:ident) => {{
                    let v = std::hint::black_box(
                        $provider::compute_exact3_surface_summary(root).unwrap(),
                    );
                    v.screen_count
                        + v.state_count
                        + v.action_count
                        + v.host_targets.len()
                        + v.audit_codes.len()
                        + v.kind.len()
                }};
            }
            total += if name == "k" {
                call!(adapted)
            } else {
                call!(original)
            };
        }
        println!("{} {total}", start.elapsed().as_nanos());
        return;
    }
    for i in 0..std::fs::read_dir(root).unwrap().count() {
        let dir = root.join(i.to_string());
        let a = original::compute_exact3_surface_summary(&dir)
            .map(|x| serde_json::to_value(x).unwrap());
        let b =
            adapted::compute_exact3_surface_summary(&dir).map(|x| serde_json::to_value(x).unwrap());
        assert_eq!(a, b, "case {i}");
        let counts = std::fs::read_to_string(dir.join("app.contract"))
            .ok()
            .and_then(|s| {
                contract_syntax::parse(&s).ok().map(|doc| {
                    doc.components
                        .iter()
                        .flat_map(|c| {
                            [
                                c.states.len(),
                                c.actions.len(),
                                c.mutations.len(),
                                c.tasks.len(),
                            ]
                        })
                        .collect::<Vec<_>>()
                })
            });
        println!("{}", serde_json::json!([counts, a]));
    }
}
