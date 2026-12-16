fn dump(words: &[u32]) -> String {
    if words.is_empty() { return "-".into(); }
    words.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

#[test]
fn cp_data_vectors_types() {
    use exact_plan::{builder::PlanBuilder, TypeKind::*};
    let mut b = PlanBuilder::default();
    let n = b.primitive(Number);
    let t = b.primitive(Bool);
    let u = b.primitive(Unit);
    let s = b.primitive(String);
    let x = b.string_enum(&["blue".into(), "red".into()]);
    let y = b.string_enum(&["blue".into(), "white".into()]);
    let a = b.record("A", &[("id",n),("field",t)]);
    let other = b.record("B", &[("id",n),("field",t)]);
    let renamed = b.record("C", &[("id",n),("changed",t)]);
    let changed = b.record("D", &[("id",n),("field",n)]);
    let list = b.list(a);
    let opt = b.option(renamed);
    let list2 = b.list(other);
    let p = b.plan();
    let mut ids = BTreeMap::new();
    let (types, fields) = projection(p,&mut ids);
    println!("VECTOR table {} {}",dump(&types),dump(&fields));
    let all = [n,t,u,s,x,y,a,other,renamed,changed,list,opt,list2,TypesId(999)];
    for i in all {
        for j in all {
            println!("VECTOR types {} {} {}",i.0,j.0,u32::from(types_compatible(p,i,p,j)));
        }
    }
    let mut deep = PlanBuilder::default();
    let mut ty = deep.primitive(Number);
    for depth in 1..=65 {
        ty = deep.list(ty);
        if depth>=63 {
            println!("VECTOR depth {depth} {}",u32::from(types_compatible(deep.plan(),ty,deep.plan(),ty)));
        }
    }
}
