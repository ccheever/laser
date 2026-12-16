use contract_syntax::{*, scope::*};

fn main() {
    let source = parse("component App\n  view\n    text \"a\" animation-timeline=P\n").unwrap();
    for n in [1000, 2000, 4000, 8000] {
        let mut scope = Scope::default();
        let mut file = source.clone();
        let view = &mut file.components[0].view;
        view.resize(n, view[0].clone());
        for (i, node) in view.iter_mut().enumerate() {
            let Node::Element { attrs, .. } = node else { unreachable!() };
            let name = format!("name{i}");
            scope.names.insert((Kind::Call, name.clone()), format!("target{i}"));
            attrs[0].name = "value".into();
            attrs[0].value = Expr::Call(name, vec![], Span::point(2, 1));
        }
        let start = std::time::Instant::now();
        rescope(&mut file, &scope).unwrap();
        println!("ns {n} {}", start.elapsed().as_nanos());
        for (i, node) in file.components[0].view.iter().enumerate() {
            let Node::Element { attrs, .. } = node else { unreachable!() };
            let Expr::Call(name, _, _) = &attrs[0].value else { unreachable!() };
            assert_eq!(name, &format!("target{i}"));
            println!("{name}");
        }
    }
}
