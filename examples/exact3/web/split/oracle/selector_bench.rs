// Compare the pinned selector, the full adapter and a view lent once.
// Fixture compilation and answer checks are outside the timed interval.
#[test]
fn web_split_selector_cost() {
    use std::{hint::black_box,time::Instant};
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/route-loading/stack-routes/app.contract");
    let (raw,_)=contract::compile_path_mapped_with_omissions(&path,false).unwrap();
    let plan=Plan::new(&raw);
    let (v,routes,derives,[router,each,seeds])=selector_rows(&plan);
    let lookup=|idx:usize| {
        let result=split_k::web_split_route_test(&v.nodes,&v.regions,&v.arms,&v.strs,&v.text,&plan.code,
            &routes,&derives,u32::try_from(idx).unwrap(),router,each,seeds).unwrap();
        assert!(result>=0);
        (result>0).then(||plan.str(plan.routes[result as usize-1].name))
    };
    let n=plan.regions.len();
    let mut matches=0;
    for idx in 0..n {
        let value=route_test(&plan,idx);
        assert_eq!(value,converted_route_test(&plan,idx));
        assert_eq!(value,lookup(idx));
        matches+=usize::from(value.is_some());
    }
    assert!(matches>0 && matches<n);
    let run=|mode| {
        let mut found=0;
        let start=Instant::now();
        for _ in 0..200 {
            for idx in 0..n {
                let i=black_box(idx);
                let answer=match mode {
                    0=>route_test(black_box(&plan),i),
                    1=>converted_route_test(black_box(&plan),i),
                    _=>lookup(i)
                };
                found+=usize::from(black_box(answer).is_some());
            }
        }
        let nanos=start.elapsed().as_nanos();
        assert_eq!(found,200*matches);
        nanos
    };
    for trial in 0..10 {
        let mut t=[0;3];
        for step in 0..3 {
            let mode=(trial+step)%3;
            t[mode]=run(mode);
        }
        if trial>0 { eprintln!("SPLIT-TIME {n} {matches} {} {} {}",t[0],t[1],t[2]); }
    }
}
