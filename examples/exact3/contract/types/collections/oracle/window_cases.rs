use super::{window_input::Loan, Collections};
use contract_syntax::File;
fn record(x: &Collections, f: &File) {
    let loan = Loan::new(x, f);
    let code = match x.check_windows(f) {
        Ok(()) => 0,
        Err(e) => {
            let i = loan.each.iter().position(|(_, at)| *at == e.span).unwrap();
            assert_eq!(e.id, "type-collection-window");
            assert_eq!(
                e.message,
                super::window_error(loan.each[i].0, e.span).message
            );
            i as u32 + 1
        }
    };
    crate::harvest::record("windows", &loan.p, &loan.pool, "", "", "", code, &[]);
}
pub(crate) fn visit(f: &File) {
    let mut x = Collections {
        declarations: f.collections().to_vec(),
        reads: f.names.collection_reads().iter().copied().collect(),
        ..Default::default()
    };
    record(&x, f);
    if x.reads.is_empty() {
        return;
    }
    x.reads.clear();
    record(&x, f);
    x.reads.extend(f.names.collection_reads());
    x.declarations.clear();
    record(&x, f);
}
pub(crate) fn extra() {
    let head="type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id origin:\n  order (id)\ncomponent Notes\n  view\n";
    let f=contract_syntax::parse(&format!("{head}    list virtualized=true height=34 estimated-item-height=5\n      for n in notes\n        text n.id\n")).unwrap();
    let mut x = Collections {
        declarations: f.collections().to_vec(),
        reads: f.names.collection_reads().iter().copied().collect(),
        ..Default::default()
    };
    assert!(!x.reads.is_empty());
    for n in 0..5 {
        x.reads.insert(contract_syntax::Span::at(66 + n, 1, 2, 0));
    }
    record(&x, &f);
    x.declarations[0].name = "other".into();
    record(&x, &f);
    x.declarations[0].name = "notes".into();
    x.declarations[0].span = contract_syntax::Span::at(3, 1, 5, 5);
    record(&x, &f);
    for tag in ["list", "column"] {
        for v in [
            "",
            " virtualized=true",
            " virtualized=false",
            " virtualized=1",
            " virtualized=\"x\"",
        ] {
            for h in ["", " height=32", " height=false"] {
                for e in [
                    "",
                    " estimated-item-height=4",
                    " estimated-item-height=true",
                ] {
                    let f = contract_syntax::parse(&format!(
                        "{head}    {tag}{v}{h}{e}\n      for n in notes\n        text n.id\n"
                    ))
                    .unwrap();
                    visit(&f)
                }
            }
        }
    }
}
