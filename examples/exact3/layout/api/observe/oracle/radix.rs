// Standalone differential stress test of the native bookmark index.
// Build beside the generated observe.rs as documented in README.md.
include!("observe.rs");
use std::collections::BTreeMap;

fn main() {
    let mut reference=BTreeMap::<u64,u64>::new();
    let mut t=vec![0;8*8192];
    let mut seed=151219u64;
    let mut step=0;
    while step<1_000_000 {
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        let k=match seed&7 {
            0=>0, 1=>u64::MAX, 2=>u32::MAX as u64, 3=>1<<32,
            4=>(seed>>8)&1023, 5=>u64::MAX-((seed>>8)&1023),
            _=>((seed>>8)&4095).wrapping_mul(0x9e3779b97f4a7c15)
        };
        match (seed>>32)&3 {
            0|1=>{
                let value=step+1;
                let expected=if reference.insert(k,value).is_some(){2}else{1};
                assert_eq!(la_obs_put(&mut t,k,value).unwrap(),expected,"insert {step} {k}");
            }
            2=>assert_eq!(la_obs_erase(&mut t,k).unwrap(),reference.remove(&k).unwrap_or(0),"erase {step} {k}"),
            _=>assert_eq!(la_obs_find(&t,k).unwrap(),reference.get(&k).copied().unwrap_or(0),"get {step} {k}"),
        }
        assert_eq!(t[3] as usize,reference.len(),"count {step}");
        let needle=if seed&128==0 {k} else {seed};
        let p=la_obs_lower_leaf(&t,needle).unwrap() as usize;
        let actual=(p!=0).then(||(t[p+1],t[p+2]));
        assert_eq!(actual,reference.range(needle..).next().map(|(&x,&y)|(x,y)),"lower {step} {needle}");
        step+=1;
    }
    println!("{step} directory operations and lower bounds matched");
}
