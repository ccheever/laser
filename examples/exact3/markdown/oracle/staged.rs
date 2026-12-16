// Force the actual adapter through narrow banks and UTF-8 windows. Emit
// complete Debug values, including owned versus borrowed segment equality.
macro_rules! collect {
    ($lib:ident) => {{
        use $lib::*;
        let mut answers = Vec::new();
        macro_rules! take {
            ($v:expr) => {
                answers.push(format!("{:?}", $v))
            };
        }
        let s = "a🐚\n".repeat(174) + "![alt](a\\(b\\))\n# tail";
        let r = Range::new(2, 19);
        let kinds = " ".repeat(1031) + r#"[{"name":"file","link":"relative"}]"#;
        let faces = " ".repeat(1033) + r#"[{"source":"x","label":"copy"}]"#;
        let a = Atoms::parse(&kinds, &faces);
        take!(&a);
        take!(plain(&s));
        take!(plain_range(&s, r, &a));
        take!(wire::style(&s, None));
        take!(selection(&s, r));
        take!(wire::edit(&s, r, "bold", ""));
        take!(wire::edit("xyz", r, "heading", &("0".repeat(1049) + "6")));
        take!(wire::edit("xyz", r, &"z".repeat(1050), ""));
        take!(pieces(&s));
        take!(segments(&s, usize::MAX));
        take!(segments_with_fences(&s, 16));
        take!(style_with(&s, None, &a));
        let mut edit = Edit::default();
        edit.replacements.push((r, s.clone()));
        take!(edit.apply("abc"));
        take!(video(&(s.clone() + ".weBm#x")));
        let mut json = String::from("same");
        wire::json_string(&mut json, &(s + "\t\n\""));
        take!(json);
        // Above 128 reduced banks even after retry. Exercise every family
        // which shares dispatch, including a segmented owned destination.
        let long = "a🐚\n".repeat(690) + "\n![alt](a\\(b\\))\n# last";
        take!(plain(&long));
        take!(plain_with(&long, &a));
        take!(plain_range(&long, r, &a));
        take!(wire::style(&long, None));
        take!(selection(&long, r));
        take!(wire::edit(&long, r, "bold", ""));
        take!(pieces(&long));
        take!(segments(&long, usize::MAX));
        take!(segments_with_fences(&long, 16));
        take!(style_with(&long, None, &a));
        take!(Atoms::parse(&(" ".repeat(4096) + &kinds), &faces));
        let e = Edit {
            replacements: vec![(r, long.clone())],
            ..Edit::default()
        };
        take!(e.apply("abc"));
        answers
    }};
}
fn main() {
    let expected = collect!(stock);
    let actual = collect!(port);
    assert_eq!(actual.len(), expected.len());
    for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
        assert_eq!(a, b, "split case {i}");
    }
    println!("matched {} staged adapter results", actual.len());
}
