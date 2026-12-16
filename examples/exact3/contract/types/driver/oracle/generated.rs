// Exercise both public APIs with the same generated branch. Compare
// owned observations so neither side can borrow the other's frames.
use crate as port;
use contract_syntax::Span;
use contract_types as stock;

macro_rules! exercise {
    ($api:ident,$i:expr,$seed:expr) => {{
        use $api::{Ref, Scope, Ty};
        let mut scope = Scope::default();
        let id = $seed;
        let r = match id % 11 {
            0 => Ref::Slot(id),
            1 => Ref::Derive(id),
            2 => Ref::Resource(id),
            3 => Ref::Mutation(id),
            4 => Ref::Action(id),
            5 => Ref::Prop(id),
            6 => Ref::Param(id),
            7 => Ref::Item(id),
            8 => Ref::Index(id),
            9 => Ref::Bound(id),
            _ => Ref::Local(id),
        };
        scope.push(vec![
            ("a".into(), r, Ty::String),
            ("a".into(), Ref::Prop(id), Ty::Number),
        ]);
        let site = Span::at(id, 2, 3, $i);
        scope.push_write_id(site, id);
        if id & 2 != 0 {
            scope.enter_action()
        }
        let mut branch = scope.clone();
        branch.push_write_id(site, !id);
        branch.push_each("item", (id & 4 != 0).then_some("index"), Ty::Bool);
        branch.push_region((id & 8 != 0).then(|| ("a".into(), Ref::Bound(id), Ty::Unit)));
        if id & 1 != 0 {
            branch.pop()
        }
        if id & 16 != 0 {
            branch.leave_action()
        }
        let key = ["a", "index", "item", "absent"][(id as usize >> 5) % 4];
        (
            format!("{:?}", scope.lookup("a")),
            format!("{:?}", branch.lookup(key)),
            scope.write_id(site),
            branch.write_id(site),
            branch.region_depth(),
            scope.in_action(),
            branch.in_action(),
            branch.component().to_owned(),
        )
    }};
}
pub fn run() {
    let mut seed = 0x73ae943du32;
    let mut compared = 0u32;
    for i in 0..1_000_000u32 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let expected = exercise!(stock, i, seed);
        let actual = exercise!(port, i, seed);
        assert_eq!(expected, actual, "case {i}, seed {seed}");
        assert!(
            crate::dr::k::missing().is_empty(),
            "uncalled export in case {i}"
        );
        compared += 1;
    }
    println!("{compared}");
}
