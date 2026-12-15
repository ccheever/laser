#![allow(dead_code, unused_imports)]
mod census {
    #[derive(Default)]
    pub struct ShadowEdit {
        pub used: bool,
        pub alternatives: std::collections::BTreeMap<u32, String>,
    }
}
mod output {
    pub fn document_sheet(s: &str) -> String {
        s.into()
    }
    pub fn append_scheme(css: &mut String, scheme: &str) {
        css.push_str(scheme)
    }
}
include!("shape_methods.rs");
fn shape(changes: u32, sheet: u32) -> Shape {
    let mut s = Shape {
        shadow: Arc::default(),
        mode_css: BTreeMap::new(),
        sheets: BTreeMap::new(),
        scripts: EditScripts::default(),
        paired_documents: Default::default(),
        environment: String::new(),
        has_omitted_styles: changes & 4 != 0,
    };
    s.sheets
        .insert(if sheet == 2 { "b" } else { "a" }.into(), sheet.to_string());
    if changes & 1 != 0 {
        s.environment.push('x')
    }
    if changes & 2 != 0 {
        s.mode_css.insert("a".into(), "x".into());
    }
    if changes & 8 != 0 {
        Arc::get_mut(&mut s.shadow).unwrap().used = true
    }
    if changes & 16 != 0 {
        s.paired_documents.insert("a".into());
    }
    if changes & 32 != 0 {
        Arc::get_mut(&mut s.shadow)
            .unwrap()
            .alternatives
            .insert(0, "x".into());
    }
    if changes & 64 != 0 {
        s.scripts.route("a", [""; 5], None)
    }
    s
}
struct Target(bool);
impl Target {
    fn is_dial(&self) -> bool {
        self.0
    }
}
include!("decisions.rs");
fn main() {
    let original = shape(0, 0);
    for bits in [
        0, 1, 2, 4, 8, 16, 32, 64, 24, 40, 127, 126, 124, 120, 104, 80, 48,
    ] {
        for sheet in 0..3 {
            let other = shape(bits, sheet);
            for op in 0..3 {
                let result = if op == 0 {
                    source(&original, &other)
                } else {
                    token(&original, &other, &Target(op == 2), "test")
                };
                let value = match result {
                    Ok(n) => n,
                    Err(e) => (-10..=-1)
                        .find(|n| design_refused(*n, "test") == e)
                        .unwrap(),
                };
                println!("{op}\t{bits}\t{sheet}\t{value}");
            }
        }
    }
    for count in 0..3 {
        for cover in [false, true] {
            let mut base = shape(0, 0);
            base.sheets.clear();
            for i in 0..count {
                base.sheets.insert(i.to_string(), "style".into());
                if cover {
                    base.paired_documents.insert(i.to_string());
                }
            }
            let result = match base.pair_color("light") {
                Ok(None) => 0,
                Ok(Some(_)) => 1,
                Err(e) => {
                    assert_eq!(e, design_refused(-10, ""));
                    -10
                }
            };
            println!("3\t{count}\t{}\t{result}", cover as u8);
        }
    }
}
