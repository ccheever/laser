#[test]
fn gd_boundary_cases() {
    use GridTrackSize as G;
    use LengthValue as L;
    let u=LayoutUnit::from_raw;
    let mut calc=CalcTable::default();
    let percent=AuthoredPercentage::from_basis_points(2500);
    let expr=CalcExpression{px:3.25,fraction:0.125,percent};
    let linear=calc.insert(expr);
    let invalid=calc.insert(CalcExpression{px:f64::NAN,..Default::default()});
    trace_spec(&G::Length(L::Calc(invalid)),None,&calc);
    let tree=CalcValue::compare(CalcFunction::Clamp,vec![
        CalcExpression{px:2.,..Default::default()}.into(),
        CalcValue::binary(CalcOperator::Multiply,expr.into(),CalcValue::Number(1.5)).unwrap(),
        CalcExpression{px:40.,..Default::default()}.into()
    ]).unwrap();
    let comparison=calc.insert_length(tree).unwrap();
    for basis in [None, Some(u(-123)),Some(u(1001)), Some(u(65536))] {
        for id in [linear,invalid,comparison] {trace_spec(&G::Length(L::Calc(id)),basis,&calc);}
    }
    calc=CalcTable::default();
    let pattern=[G::Auto,G::MaxContent,G::MinContent];
    for i in [i64::MIN,-4,-1,0,1,3,7,i64::MAX] {
        let _=Track::new(i,(2,None),&pattern,None,&calc);
    }
    for basis in [None,Some(u(997))] {
        for v in [L::Auto,L::Px(-7.),L::Px(f32::NAN),L::Px(f32::INFINITY),L::Percent(-0.2),L::Percent(0.7),L::Percent(f32::INFINITY),L::AuthoredPercent(percent),L::Keyword(SizeKeyword::Stretch),L::Keyword(SizeKeyword::Content)]{
            for t in [G::Length(v),G::FitContent(v),G::MinLength([v,L::Px(4.)]),G::MinLength([L::Auto,v])] {
                trace_spec(&t,basis,&calc);
            }
        }
        for f in [f32::NAN,f32::INFINITY,f32::NEG_INFINITY,-1.,-0.,f32::from_bits(1),0.125,1.,1048576.,f32::MAX] {
            trace_spec(&G::Fr(f),basis,&calc);
        }
        let pair=|a,b|G::MinMax(Box::new((a,b)));
        for t in [pair(G::Length(L::Px(4.)),G::Length(L::Px(1.))), pair(G::Fr(f32::NAN),G::Fr(f32::INFINITY)),pair(G::Fr(1.),G::Fr(f32::INFINITY)),pair(pair(G::Fr(f32::NAN),G::Length(L::Percent(0.1))),G::Auto)] {
            trace_spec(&t,basis,&calc);
        }
    }
    use Breadth::*;
    use IntrinsicStage as S;
    for s in [S::Minimum,S::MinContent,S::MaxAuto,S::MaxContent,S::MinLimit,S::MaxLimit] {
        for flags in 0..32 {
            let c=Contribution {minimum:u(7),explicit_minimum:u(3),min_content:u(12),max_content:u(42),fixed_max:(flags&16!=0).then_some(u(10)),..Default::default()};
            s.value(c,flags&1!=0,flags&2!=0,flags&4!=0,flags&8!=0);
        }
        for min in [Auto,Fixed(u(5)),MinContent,MaxContent] {
            for max in [Auto,MinContent,MaxContent,Fit(u(11)),Fixed(u(9)),Flex(ONE_FR)] {
                let mut t=Track{min,max,base:u(5),limit:None,collapsed:false,..Track::collapsed()};
                s.trace(&t,u(20),false,1<<35,13);
                t.limit=Some(u(2));
                s.trace(&t,u(2),true,-1<<35,15);
                s.trace(&t,u(20),false,42,99);
            }
        }
    }
}
