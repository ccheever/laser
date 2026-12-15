mod projection;
mod sym_cases;
mod world_cases;
include!(concat!(env!("VFY_BUILD"), "/original.rs"));
mod requests {
    pub use crate::failure_view::{failure_read, Target};
}
mod journal;
mod panics;
#[allow(dead_code)]
mod replay {
    pub struct Reached {
        pub key: u64,
        pub checkpoint: String,
        pub inputs: Vec<String>,
    }
    pub struct Dir(pub std::path::PathBuf);
    pub fn fresh() -> Result<std::path::PathBuf, String> {
        let path = std::env::temp_dir().join(format!("vfy-child-{}", std::process::id()));
        std::fs::create_dir(&path).map_err(|e| e.to_string())?;
        Ok(path)
    }
}
#[allow(dead_code)]
mod walk {
    pub trait Inspect {
        fn pending_more(&self, name: &str) -> bool;
        fn scrollable(&self) -> Vec<u32> {
            unreachable!()
        }
        fn deadline(&self) -> Option<exact_engine_api::Deadline> {
            unreachable!()
        }
        fn scene(&mut self, _: crate::key::Schema) -> Result<crate::key::Snapshot, String> {
            unreachable!()
        }
        fn failure_read(
            &mut self,
            _: crate::requests::Target,
            _: crate::key::Schema,
        ) -> Result<bool, String> {
            unreachable!()
        }
        fn canonical(
            &self,
            _: exact_core_engine::CanonicalCoreOptions,
        ) -> exact_core_engine::CanonicalCore {
            unreachable!()
        }
    }
}
mod index;
mod scan;
mod scene;
mod witness;
mod inventory {
    use exact_session_verify::canonical::{self, StaticClass, CLOSED_STATICS};
    use std::path::Path;
    include!("adapter/inventory.rs");

    pub fn run() {
        for &(path, name, class) in CLOSED_STATICS {
            let tag = match class {
                StaticClass::Fixed => 1,
                StaticClass::CrossSessionCounter => 2,
                StaticClass::InternTable => 3,
                StaticClass::Diagnostic => 4,
            };
            assert_eq!(
                vfy::vfy_static_class(path.as_bytes(), name.as_bytes()).unwrap(),
                tag
            );
            println!("{}", serde_json::json!([path, name, tag]));
        }
        let root = std::env::var("RUST_TREE").unwrap();
        let root = Path::new(&root);
        let expected = canonical::verify_closed_statics_inventory(root);
        assert_eq!(verify_closed_statics_inventory(root), expected);
        eprintln!("inventory {expected:?}");
        let temp = std::env::temp_dir().join(format!("vfy-inventory-{}", std::process::id()));
        let src = temp.join("scene/src");
        std::fs::create_dir_all(&src).unwrap();
        for file in [
            "z.rs",
            "nested/b.rs",
            "x_tests.rs",
            "tests.rs",
            "a_tests/a.rs",
            "q.txt",
            "A.rs",
            ".rs",
        ] {
            let path = src.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "static A: u8;\n\nstatic B: u8;\n".repeat(9)).unwrap();
        }
        std::fs::write(src.join("a.rs"), [255]).unwrap();
        let want = canonical::verify_closed_statics_inventory(&temp);
        let got = verify_closed_statics_inventory(&temp);
        assert_eq!(inventory_pages(&temp, 1), want);
        for n in 0..65 {
            let files: Vec<Entry> = (0..n)
                .map(|i| (format!("{i}").into(), vec![(i * 17 % 11) as u8]))
                .collect();
            let mut sorted: Vec<usize> = (0..n).collect();
            sorted.sort_by_key(|&i| (&files[i].1, &files[i].0));
            assert_eq!(external_order(&files), sorted);
        }
        std::fs::remove_dir_all(&temp).unwrap();
        assert!(want.is_err());
        assert_eq!(got, want);
    }
}

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "bench" => {
            sym_cases::bench();
            scene::bench();
            witness::bench();
            panics::bench();
            journal::bench();
            world_cases::bench();
            projection::bench();
        }
        "failure_view" => witness::run(),
        "orbit" => sym_cases::orbit(),
        "symmetry" => sym_cases::analysis(),
        "scene" => scene::run(),
        "child" => journal::run(),
        "world" => world_cases::run(),
        "carrier" => world_cases::carrier(),
        "key" => projection::run(),
        "--session" => journal::child(),
        "seed" => panics::run(),
        "scan" => scan::run(),
        "index" => index::run(),
        "inventory" => inventory::run(),
        _ => panic!(),
    }
}
