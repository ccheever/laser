pub fn check_pattern(){
    let skip=std::env::args().len()>1;
    let mut seed=1186u64;
    let mut rng=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};
    let mut counts=[0usize;6];
    for _ in 0..1_000_000{
        let mut s=String::new();
        for _ in 0..rng()%48{
            s.push(['P','D','W','E','^','~','|','X',' ','\0','\n','\t','א','é','。','🍀'][rng()%16]);
        }
        let i=rng()%6;
        let mode=[WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::PreWrap,WhiteSpace::PreLine,WhiteSpace::BreakSpaces][i];
        let expected=drawn(&s,mode);
        let actual=if skip{Node::default()}else{k_drawn(&s,mode)};
        assert_eq!(expected,actual,"pattern mismatch {s:?} {mode:?}");
        counts[i]+=1;
    }
    println!("{}",serde_json::json!(counts));
}
