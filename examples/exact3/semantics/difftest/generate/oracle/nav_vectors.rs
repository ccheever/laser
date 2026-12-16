// Only the stock copy records arguments passed into the expression and
// literal generators. Their RNG positions are part of the call contract.
thread_local! {
    static REPLIES: std::cell::RefCell<Vec<(u32,u64,u64,String)>> = Default::default();
}
fn replied(kind:u32, before:u64, after:u64, value:String)->String {
    REPLIES.with_borrow_mut(|v| v.push((kind,before,after,value.clone())));
    value
}
pub(super) fn vectors() {
    use crate::{hex,rng};
    println!("T {}",hex(TABLE));
    let size=super::Size::default();
    for seed in 0..16 {
        let mut g=Gen::new(seed,&size);
        let mut decls=String::new();
        let types=g.nav_derives(&mut decls);
        let state=*rng::state(&mut g.rng);
        let mut line=format!("D {seed} {state}");
        for ((name,ty),decl) in types.iter().zip(decls.split_inclusive('\n')) {
            let code=match ty {Ty::Num=>0, Ty::Str=>1,Ty::List(t) if **t==Ty::Str=>2,_=>unreachable!()};
            let expr=decl.strip_prefix(&format!("  derive {name} = ")).unwrap().strip_suffix('\n').unwrap();
            line.push_str(&format!(" {code}:{}:{}:{}",hex(name),hex(expr),hex(decl)));
        }
        println!("{line}");
    }
    for seed in 0..512 {
        REPLIES.with_borrow_mut(|v|v.clear());
        let mut g=Gen::new(seed,&size);
        let nav=if seed%2==0 {"nav"} else {g.wrote("nav");"navWas"};
        let pad=if seed%3==0 {"   "} else {""};
        let result=g.nav_stmt(&Env::default(),pad);
        let state=*rng::state(&mut g.rng);
        let mut line=format!("V {seed} {state} x{} {} {}",hex(pad),hex(nav),hex(&result));
        for (kind,before,after,arg) in REPLIES.take() {
            line.push_str(&format!(" {kind}:{before}:{after}:{}",hex(&arg)));
        }
        println!("{line}");
    }
}
pub(super) fn clear_trace(){REPLIES.with_borrow_mut(|v|v.clear());}
