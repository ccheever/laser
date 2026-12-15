pub fn vectors() {
    use SurfaceType as S;
    use contract_syntax::IdCarrier;
    let mut shapes = Shapes::default();
    shapes
        .map
        .insert("R".into(), vec![("name".into(), Ty::String)]);
    for t in [
        Ty::Enum(vec!["X".into()]),
        Ty::Id("s".into(), IdCarrier::String),
        Ty::Id("n".into(), IdCarrier::Number),
        Ty::TaggedEnum("T".into()),
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Option(Box::new(Ty::Number)),
        Ty::List(Box::new(Ty::Bool)),
        Ty::BoundedList(Box::new(Ty::Unit), 2),
        Ty::Record("R".into()),
        Ty::Action(None),
        Ty::Unknown,
    ] {
        for (i, p) in [Position::Argument, Position::Item, Position::Field]
            .into_iter()
            .enumerate()
        {
            let tag = match S::checked(&t, &shapes, p) {
                S::Number => 0,
                S::String => 1,
                S::Enum(_) => 2,
                S::Bool => 3,
                S::Unit => 4,
                S::Option => 5,
                S::List(_) => 6,
                S::Record(_) => 7,
                S::NestedRecord => 8,
                S::NestedList => 9,
                S::Action => 10,
                S::Unknown => 11,
            };
            crate::packet(
                4,
                &crate::Pack::default(),
                &[
                    crate::pack::ty(&t),
                    matches!(t, Ty::Id(_, IdCarrier::Number)) as u32,
                    crate::pack::count(i),
                ],
                &[tag],
                "",
            );
        }
    }
}
