#[path="../src/lock.rs"]
mod reference;
mod inventory;
#[path="adapted.rs"]
mod adapted;
use std::collections::BTreeSet;

mod tree_cases;
mod link_cases;
mod selection_cases;
mod stock_cache;
mod adapted_cache;
mod cache_cases;
mod lock_cases;
fn main() {
    let n=std::env::args().nth(1).unwrap().parse().unwrap();
    tree_cases::run(n);
    link_cases::run(n);
    selection_cases::run(n);
    cache_cases::run();
    lock_cases::run(n);
    let empty="version=3\npackage=[{name='',version=''}]";
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    let stock=std::panic::catch_unwind(||reference::projection(empty,&BTreeSet::new()));
    let actual=std::panic::catch_unwind(||adapted::projection(empty,&BTreeSet::new()));
    std::panic::set_hook(hook);
    assert!(stock.is_err() && actual.is_err());
    let mut random=0xf17c529du32;
    let mut compared=0;
    let mut accepted=0;
    for _ in 0..n {
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        let tag=random>>28;
        let version=if tag==0 {9} else {3+(random&1)};
        let name=format!("n{}",random%213);
        let other=format!("p{}",random>>10);
        let dep=match tag {
            1=>"missing".to_owned(),
            2=>name.clone(),
            3=>format!("{other} 2"),
            4=>format!("{other} 2 (s)"),
            5=>format!("{other}','{other}"),
            _=>other.clone(),
        };
        let mut s=format!("version={version}\npackage=[{{name='{name}',version='1',dependencies=['{dep}']}},{{name='{other}',version='2',source='s'}}]");
        match tag {
            6=>s.push_str("\n[[package]]\nname='x'\nversion='1'\n"),
            7=>s.push_str("\npackage=[]"),
            8=>s.truncate((random as usize)%s.len()),
            9=>s=s.replace("name=", "alias="),
            10=>s=s.replace("version='2'","version=2"),
            11=>s=s.replace("package=","package = # bad\n"),
            12=>s=s.replace("source='s'","source=\"é\\t\\n\""),
            13=>s=s.replace("version='1'","version=\"\\u0300\""),
            14=>s.push_str("\n# ignored\n"),
            _=>(),
        }
        let names:BTreeSet<_>=[name.as_str()].into();
        let a=reference::projection(&s,&names);
        let b=adapted::projection(&s,&names);
        assert_eq!(a,b,"input {s:?}");
        compared+=1;
        accepted+=a.is_some() as usize;
    }
    println!("compared={compared} accepted={accepted}");
}
