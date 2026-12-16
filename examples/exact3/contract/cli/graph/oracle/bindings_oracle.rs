#[path = "abi/bindings.rs"]
#[allow(dead_code)]
mod k;
use std::collections::BTreeSet;

fn name_error(id: &str, message: String, _: ()) -> String {
    assert_eq!(id, "contract-use-unknown");
    message
}
mod pinned {
    use super::*;
    pub struct Shape {
        pub name: String,
    }
    pub struct Module {
        pub declared: String,
        pub imported: bool,
        pub view_only: bool,
    }
    pub struct File {
        pub modules: Vec<Module>,
        pub shapes: Vec<Shape>,
    }
    pub struct Unit {
        pub file: File,
    }
    pub struct Sources {
        pub linked_locals: BTreeSet<String>,
    }
    pub struct Loader {
        pub units: Vec<Unit>,
        pub sources: Sources,
    }
    pub struct ImportedNames {
        pub types: BTreeSet<String>,
        pub all: bool,
    }
    impl Loader {
        pub fn expected(
            &mut self,
            name: &str,
            imported: Option<&ImportedNames>,
            names: &BTreeSet<String>,
            view_only: bool,
        ) -> Result<(), Vec<String>> {
            let unit = 0;
            let span = ();
            let described = "import";
            include!("bindings_pin.in")
        }
    }
}
use pinned::*;
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 1827467u32;
    let mut rand = |m: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % m
    };
    let words = ["", "a", "a.b", ".", "x", "é", "😀", "\0", "y.z", "\n"];
    let mut seen = 0;
    for i in 0..n {
        let name = ["local/", "local/x", "local", "other", "local/é", ""][rand(6)];
        let (all, linked, view) = (rand(2) == 1, rand(2) == 1, rand(2) == 1);
        let mut word = || words[rand(words.len())].to_owned();
        let imported = ImportedNames {
            types: (0..i % 3).map(|_| word()).collect(),
            all,
        };
        let names: BTreeSet<_> = (0..i % 5).map(|_| word()).collect();
        let shapes = (0..(i / 3) % 4).map(|_| Shape { name: word() }).collect();
        let modules = (0..(i / 5) % 5)
            .map(|j| Module {
                declared: word(),
                imported: (i + j) % 2 == 1,
                view_only: (i + j) % 3 == 1,
            })
            .collect();
        let file = File { shapes, modules };
        let mut bytes = vec![];
        let mut pack = |s: &str| {
            let first = bytes.len() as u32;
            bytes.extend_from_slice(s.as_bytes());
            k::CliGraphWord {
                first,
                last: bytes.len() as u32,
            }
        };
        let t: Vec<_> = imported.types.iter().map(|s| pack(s)).collect();
        let v: Vec<_> = names.iter().map(|s| pack(s)).collect();
        let sh: Vec<_> = file.shapes.iter().map(|s| pack(&s.name)).collect();
        let m: Vec<_> = file.modules.iter().map(|s| pack(&s.declared)).collect();
        let bits = |f: &File| {
            f.modules
                .iter()
                .map(|m| m.imported as u8 + 2 * m.view_only as u8)
                .collect::<Vec<_>>()
        };
        let mut flags = bits(&file);
        let mut loader = Loader {
            units: vec![Unit { file }],
            sources: Sources {
                linked_locals: linked.then(|| name.to_string()).into_iter().collect(),
            },
        };
        let expected = loader.expected(name, Some(&imported), &names, view);
        let got = k::cli_graph_bind(
            &bytes,
            name.as_bytes(),
            &t,
            &v,
            &sh,
            &m,
            all,
            linked,
            view,
            &mut flags,
        )
        .unwrap();
        let actual = if got == 0 {
            Ok(())
        } else {
            let j = usize::try_from(got).unwrap() - 1;
            let (kind, s) = if j < t.len() {
                ("type", imported.types.iter().nth(j).unwrap())
            } else {
                ("value", names.iter().nth(j - t.len()).unwrap())
            };
            Err(vec![format!("import, exports no {kind} named `{s}`")])
        };
        assert_eq!(
            (actual, flags),
            (expected, bits(&loader.units[0].file)),
            "case {i} {name} {bytes:?} {t:?} {v:?} {sh:?} {m:?} {all} {linked} {view}"
        );
        seen += 1;
    }
    println!("{{\"bindings\":{seen}}}");
}
