pub(crate) fn locate(
    c: &Component,
    sh: &Shapes,
    sc: &Scope,
    key: &str,
    r: Ref,
    at: Span,
    other: Span,
) -> (&'static str, Span) {
    let names = Names::new(c);
    let bindings = calls::Bindings::default();
    let mut sink = Sink::default();
    let mut ct = ComponentTypes::default();
    let mut cx = Cx {
        c,
        names: &names,
        ct: &mut ct,
        shapes: sh,
        sink: &mut sink,
        lifted: false,
        bindings: &bindings,
        written: vec![],
    };
    let lets = Lets {
        bound: vec![(key, at)],
        patterns: vec![("item", other), (key, other)],
        later: Vec::new(),
    };
    let _ = sc;
    cx.write_shadow(key, other, r, &lets)
}
