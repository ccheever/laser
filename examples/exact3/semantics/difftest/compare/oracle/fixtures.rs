fn dt_property_fixtures() {
    let dir = leanrun::project().join("corpus/properties");
    let mut files = vec![];
    collect(&dir,&mut files).unwrap();
    files.sort();
    let mut paired=0;
    let mut observations=0;
    for path in &files {
        let source=std::fs::read_to_string(path).unwrap();
        let name=path.strip_prefix(leanrun::project()).unwrap().to_str().unwrap();
        let stock=property_corpus::cases(path,name,&source);
        let got=dt_companions::cases(path,name,&source);
        assert_eq!(format!("{stock:?}"),format!("{got:?}"),"{name}");
        let Ok(Some(cases))=stock else {continue};
        paired+=1;
        for s in cases {
            let plan=compile(&s.case).unwrap();
            let oracle=oracle::Oracle::for_case(&plan,&s.case);
            let (lines,_)=observe::run(plan,oracle,&s.case.events);
            for trace in [&lines[..],&[][..]] {
                for announce in [false,true] {
                    let want=property_corpus::check(&s.case,trace,announce);
                    assert_eq!(want,dt_companions::check(&s.case,trace,announce),"{name}");
                    observations+=1;
                }
            }
        }
    }
    assert!(paired>0 && observations>0);
    println!("DT_SIDECARS {} {paired} {observations}",files.len());
}

fn dt_corpus_fixtures() {
    let dir = leanrun::project().join("corpus");
    let inputs = [dir.join("properties"), dir.join("counter.contract"), dir.join("routes")];
    let (expected, errors) = corpus(&inputs).unwrap();
    let (actual, got) = dt_programs::corpus(&inputs).unwrap();
    assert_eq!(errors,got);
    assert_eq!(expected.len(),actual.len());
    assert!(!expected.is_empty());
    let mut checks=0;
    for (s,t) in expected.iter().zip(actual.iter()) {
        assert_eq!(format!("{s:?}"),format!("{t:?}"));
        let Ok(p)=compile(&s.case) else {continue};
        let oracle=oracle::Oracle::for_case(&p,&s.case);
        let (lines,_)=observe::run(p.clone(),oracle,&s.case.events);
        for trace in [&lines[..],&[][..]] {
            assert_eq!(expectations_on(s,&p,trace),dt_programs::expectations_on(t,&p,trace));
            checks+=1;
        }
    }
    assert!(checks>0);
    println!("DT_PROGRAMS {} {} {checks}",actual.len(),got.len());
}
