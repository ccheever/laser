fn hint_packet(
    file: &File,
    c: &Component,
    name: &str,
    shadowed: &[&str],
    timer: bool,
    call: bool,
) -> super::Pack {
    let mut p = super::Pack::default();
    p.string(name);
    p.word(timer as u32);
    p.word(call as u32);
    p.count(c.actions.len() + c.props.len() + c.injects.len());
    p.count(shadowed.len());
    p.count(file.fns.len());
    p.count(file.shapes.len());
    for action in &c.actions {
        p.string(&action.name);
        p.word(0);
    }
    for arg in c.props.iter().chain(&c.injects) {
        p.string(&arg.name);
        p.word(match &arg.ty {
            Some(TypeExpr::Action(..)) => 1,
            Some(TypeExpr::Named(name, _)) if name == "action" => 2,
            _ => 3,
        });
    }
    for s in shadowed {
        p.string(s)
    }
    for f in &file.fns {
        p.string(&f.name)
    }
    for s in &file.shapes {
        p.string(&s.name)
    }
    p
}
