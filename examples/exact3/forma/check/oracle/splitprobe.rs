    c.axes();c.dials();c.declare();assert!(c.kinds().is_none());c.errors.clear();
    let t=&design.tokens[0];
    let light=c.fold_at(0,&t.value);
    let dark=c.fold_at(0,&t.whens[0].value);
    let failures=std::mem::take(&mut c.errors);
    let result=c.under_value(0,0,0,None);
    (light,dark,result,c.errors,failures)
}
