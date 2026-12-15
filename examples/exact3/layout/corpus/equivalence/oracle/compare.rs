pub(super) fn compare_rules(){
    use crate::ranges::{seeds,Set};
    for (a,b,map) in differences(){
        assert_eq!(first_difference(&a,&b,&map),forwarded::first_difference(&a,&b,&map),"rewrite mismatch: frame");
    }
    let panic_text=|r:std::thread::Result<Result<(),String>>|{
        let p=r.unwrap_err();
        p.downcast_ref::<String>().cloned().unwrap_or_else(||p.downcast_ref::<&str>().unwrap().to_string())
    };
    let a=vec![None];
    for map in [vec![],vec![1],vec![usize::MAX]]{
        let x=panic_text(std::panic::catch_unwind(||first_difference(&a,&a,&map)));
        let y=panic_text(std::panic::catch_unwind(||forwarded::first_difference(&a,&a,&map)));
        assert_eq!(x,y,"rewrite mismatch: map panic");
    }
    let mut n=0;
    let mut counts=[0usize;4];
    let mut declined=[0usize;4];
    let mut nodes=0;
    let mut inspect=|name:&str,doc:&Node,solve:bool|{
        let plan=expected_structure(doc);
        assert_eq!(plan,forwarded::structure(doc),"rewrite mismatch: structure {name} {doc:?}");
        let mut a=doc.clone();
        let mut b=doc.clone();
        let ax=swap_box_sizing(&mut a);
        let bx=forwarded::swap_box_sizing(&mut b);
        assert_eq!((ax,a),(bx,b),"rewrite mismatch: swap {name}");
        let mut a=doc.clone();
        let mut b=doc.clone();
        mirror(&mut a,true);
        forwarded::mirror(&mut b,true);
        assert_eq!(a,b,"rewrite mismatch: mirror {name}");
        let mut a=doc.clone();
        let mut b=doc.clone();
        let (mut m,mut q,mut owners,mut other)=(vec![],vec![],vec![],vec![]);
        let x=wrap_text(&mut a,&mut m,&mut 0,&mut owners);
        let y=forwarded::wrap_text(&mut b,&mut q,&mut 0,&mut other);
        assert_eq!((x,a,m,owners),(y,b,q,other),"rewrite mismatch: span {name}");
        if solve {
            for rule in RULES{
                let a=check(rule,doc);
                let b=forwarded::check(rule,doc);
                assert_eq!(a,b,"rewrite mismatch: rule {rule:?} {name}");
                if a.is_some(){counts[rule as usize]+=1;}else{declined[rule as usize]+=1;}
            }
        }
        nodes+=doc.count();
        n+=1;
    };
    for (i,doc) in examples().iter().enumerate(){inspect(&format!("boundary {i}"),doc,false);}
    for seed in seeds(Set::Development){
        inspect(&format!("seed {seed}"),&crate::generate::generate(seed),true);
    }
    let mut controls=super::equivalent_tests::control_documents();
    controls.extend(super::style_support::buttons());
    controls.extend(super::style_support::named_grid_lines());
    controls.extend(super::style_support::length_math());
    controls.extend(super::columns::sizing());
    controls.extend(super::columns::balancing());
    controls.extend(super::columns::boundaries());
    controls.extend(super::column_nested::nested());
    controls.extend(super::column_nested::lines());
    controls.extend(super::column_nested::placed());
    controls.extend(super::column_nested::spanners());
    controls.extend(super::column_nested::balanced());
    for (name,doc) in controls {inspect(&name,&doc,true);}
    println!("COMPARED {}",serde_json::json!({"documents":n,"nodes":nodes,"applied":counts,"declined":declined}));
}
