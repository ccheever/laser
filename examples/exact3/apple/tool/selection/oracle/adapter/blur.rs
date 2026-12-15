fn foreground_blur(plan:&exact_plan::Plan) -> bool {
    let t=at_views::bytecode::Tables::new(plan);
    let mut work=vec![0;t.p.len()];
    let mut values=vec![0;2*(t.p.len()+plan.code.len())+8];
    loop {
        match crate::at_bridge::at_selection_foreground_blur(&t.p,&t.text,&plan.code,&mut work,&mut values).unwrap() {
            0=>return false,
            1=>return true,
            2=>values.resize(values.len().checked_mul(2).unwrap(),0),
            _=>unreachable!()
        }
    }
}
