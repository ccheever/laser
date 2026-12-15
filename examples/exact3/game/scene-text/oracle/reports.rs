use crate::{reference as r, Fault};
pub fn record() {
    for name in ["", "a", "🚪", "a\n\0\t", "a::A", "🧩/value", "`"] {
        for n in 0..4 {
            let mut data = Vec::new();
            let mut v = r::Verdict {
                digest: 0,
                diagnostics: vec![],
                parts: vec![],
                assets: vec![],
                work: r::Work::default(),
            };
            let field = |d: &mut Vec<u8>, s: &str| {
                d.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                d.extend(s.as_bytes());
            };
            field(&mut data, name);
            let f = Fault::syntax(name, name);
            field(&mut data, &f.message);
            field(&mut data, &f.clone().nearest(None).fix);
            field(&mut data, &f.nearest(Some(name.into())).fix);
            data.push(n);
            for i in 0..n {
                let d = r::Diagnostic {
                    file: name.into(),
                    pos: r::Pos {
                        line: i as u32,
                        col: 1,
                    },
                    fault: r::Fault {
                        id: "K-syntax",
                        message: name.into(),
                        expected: "".into(),
                        at: "".into(),
                        nearest: None,
                        fix: name.into(),
                    },
                };
                field(&mut data, &d.to_string());
                v.diagnostics.push(d)
            }
            field(&mut data, &v.report());
            for b in data {
                print!("{b:02x}")
            }
            println!();
        }
    }
}
