mod bridge;
mod scopes;
use bridge::{expressions, publish, FAILED, NONE};
use contract_syntax::{parse, Expr};
use contract_types::{check_all, check_all_expanded, infer, routes, Checked, Ty};

fn pure(e: &Expr) -> u32 {
    if e.walk().any(|x| match x {
        Expr::Ident(n, _) => n == "now",
        Expr::Call(n, _, _) => matches!(
            &**n,
            "now"
                | "performanceNow"
                | "exactTime"
                | "frame"
                | "measure"
                | "go"
                | "back"
                | "select"
                | "replace"
                | "push"
                | "pop"
                | "reset"
                | "open"
        ),
        _ => false,
    }) {
        2
    } else {
        1
    }
}
fn main() {
    let mut totals = [0usize; 6];
    let inputs=[
        "component App\n  state n = 3\n  derive sum = n + performanceNow()\n  derive letIt = n\n  view\n    text \"ok\"\n",
        "component App\n  view\n    Child()\ncomponent Child\n  state inner = 33\n  view\n    text \"lifted\"\n",
        "routes nav\n  tab home \"/\"\n    post \"/post/:post\" render=build pages=posts(\"public\", 50)\n  person \"/people/:person\" render=cached pages=people()\ncomponent A\n  view\n    text \"a\"\n",
        "component App\n  derive broken = missing\n  view\n    text \"no\"\n",
        "component App\n  state b = true\n  derive xs = [1, 2]\n  derive pick = b ? some(4) : none\n  view\n    text \"done\"\n"
    ];
    for (i, source) in inputs.iter().enumerate() {
        let file = parse(source).unwrap();
        let result = if i == 1 {
            check_all_expanded(&file, true, |_| false, None)
        } else {
            check_all(&file, false, |_| false, None)
        };
        let generation = 10 + i as u32;
        let p = publish(&result, generation, 20, 30, 40);
        assert_eq!(&p.header[..3], &[generation, 2, 20]);
        match result {
            Ok(ref checked) => {
                assert_ne!(i, 3);
                assert_eq!(&p.header[3..5], &[30, 40]);
                assert_eq!(p.header[6], 0);
                let root = &checked.expanded.root;
                if i == 1 {
                    assert!(file.components[0].states.is_empty() && root.states.len() == 1);
                }
                let scope = checked
                    .types
                    .component_scope(root, &checked.types.components[0]);
                let exprs = expressions(checked);
                assert_eq!(p.header[5] as usize, exprs.len());
                for (slot, e) in exprs.iter().enumerate() {
                    let row = &p.entries[slot * 9..][..9];
                    assert_eq!((row[0], row[1], row[5]), (slot as u32, 1, slot as u32));
                    assert_eq!(p.spans[row[6] as usize], e.span());
                    let name = if let Expr::Ident(name, _) = e {
                        p.strings
                            .iter()
                            .position(|s| s == name)
                            .map_or(NONE, |x| x as u32)
                    } else {
                        NONE
                    };
                    assert_eq!(p.directory.infer(&p, slot as u32, 1, name), row[2]);
                    assert_eq!(row[3], pure(e));
                    assert_eq!(
                        row[4],
                        routes::is_external_pages_call(e, &checked.types.shapes) as u32
                    );
                    let answer = infer(e, &scope, &checked.types.shapes);
                    match answer {
                        Err(_) => {
                            assert_eq!(row[2], FAILED);
                            totals[4] += 1;
                        }
                        Ok(t) => {
                            let tag = match t {
                                Ty::Enum(_) => 0,
                                Ty::Id(..) => 1,
                                Ty::TaggedEnum(_) => 2,
                                Ty::Number => 3,
                                Ty::String => 4,
                                Ty::Bool => 5,
                                Ty::Unit => 6,
                                Ty::Option(_) => 7,
                                Ty::List(_) => 8,
                                Ty::BoundedList(..) => 9,
                                Ty::Record(_) => 10,
                                Ty::Action(_) => 11,
                                Ty::Unknown => 12,
                            };
                            assert_eq!(p.types[3 + row[2] as usize * 4], tag);
                        }
                    }
                    totals[1] += 1;
                    totals[2] += (row[3] == 2) as usize;
                    totals[3] += row[4] as usize;
                    println!("entry {i} {row:?}");
                }
                if i == 0 {
                    active_scope(checked);
                }
                totals[0] += 1;
            }
            Err(ref errors) => {
                assert_eq!(i, 3, "{errors:?}");
                assert!(!errors.is_empty());
                assert_eq!(&p.header[3..], &[NONE, NONE, 0, errors.len() as u32]);
                for (r, e) in p.errors.chunks_exact(7).zip(errors) {
                    let s = e.span;
                    assert_eq!(p.strings[r[0] as usize], e.id);
                    assert_eq!(p.strings[r[1] as usize], e.message);
                    assert_eq!(&r[3..], &[s.line, s.col, s.end_col, s.source_id]);
                    println!("error {} {r:?}", e.id);
                    totals[5] += 1;
                }
            }
        }
    }
    assert!(totals.iter().all(|n| *n > 0), "{totals:?}");
    println!("publication {totals:?}");
}

fn active_scope(checked: &Checked<'_>) {
    use contract_types::Ref;
    let root = &checked.expanded.root;
    let mut p = bridge::Publication::open(80, 0, 1, 1);
    let mut dir = scopes::Directory::open(80);
    let parent = dir.component(&mut p, checked, 0, root);
    let scope = checked
        .types
        .component_scope(root, &checked.types.components[0]);
    let (child, inner) = scopes::call(
        &mut p,
        &mut dir,
        parent,
        &scope,
        vec![("n".to_string(), Ref::Param(3), Ty::String)],
    );
    let name = p.name("n");
    let number = p.ty(&Ty::Number);
    let text = p.ty(&Ty::String);
    let e = &root.derives[1].expr;
    let calc = &root.derives[0].expr;
    for (id, s) in [(parent, &scope), (child, &inner)] {
        p.expression(71, id, 201, e, s, &checked.types.shapes);
        p.expression(72, id, 202, calc, s, &checked.types.shapes);
    }
    p.finish(&[]);
    assert_eq!(dir.infer(&p, 71, parent, name), number);
    assert_eq!(dir.infer(&p, 71, child, name), text);
    assert_eq!(dir.infer(&p, 72, parent, NONE), number);
    assert_eq!(dir.infer(&p, 72, child, NONE), FAILED);
    assert_eq!(dir.infer(&p, 73, child, NONE), NONE);
    println!("scopes {parent} {child} {number} {text}");
}
