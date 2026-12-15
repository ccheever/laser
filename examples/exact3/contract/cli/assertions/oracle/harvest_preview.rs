include!("preview_input.rs");
fn preview_vectors() {
    for s in [
        include_str!("preview.contract"),
        "component App:\n  view:\n    text(\"ok\")",
        "component App:\n  view:\n    text(\"ok\")\npreview \"A\" (width=390, reduced-motion=true, scheme=\"dark\", height=1.5):\n  column:\n    App()\n    App()\npreview \"B\" (reduced-motion=false):\n  App()",
        "component App:\n  view:\n    text(\"ok\")\npreview \"C\" (width=100, height=320, scheme=foo):\n  App()",
    ] {
        let mut f=contract_syntax::parse(s).unwrap();
        if s.contains("width=100") { f.names.vnext_mut().previews[0].options[1].name="width".into(); }
        let (rows,text)=preview_input(&f);
        let output=contract::previews_json(&f).to_string();
        println!("preview\t{}\t{}\t{}",hex(&rows),hex(&text),hex(output.as_bytes()));
    }
}
