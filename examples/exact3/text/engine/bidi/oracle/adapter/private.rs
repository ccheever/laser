#[cfg(test)]
struct BreakInput {visible:Flow,original:Vec<usize>,cells_visited:usize}
#[cfg(test)]
async fn project_break_input(flow:&Flow,styles:&[TextStyle],newline:bool,work:&mut Work)->BreakInput{
    let mut job=open(Default::default(),1|((newline as u32)<<3),flow.text.len(),work);
    let mut visible=Flow::default();
    project(&mut job,flow,styles,Some(&mut visible),work).await;
    let original=(0..=visible.cells.len()).map(|i|job.original(0,visible.byte(i) as u64).unwrap() as usize).collect();
    BreakInput{visible,original,cells_visited:job.visits(0).unwrap() as usize}
}
#[cfg(test)]
struct Restored {breaks:Vec<CssBreak>,cells_read:usize}
#[cfg(test)]
async fn restore_breaks(found:Vec<CssBreak>,visible:&Flow,original:&[usize],flow:&Flow,styles:&[TextStyle],
    hanging:&[usize],flags:[bool;4],work:&mut Work)->Restored{
    let [both,end,spaces,separated]=flags;
    let mut job=open(Default::default(),1|((both as u32)<<1)|((end as u32)<<2)|((spaces as u32)<<4)|((separated as u32)<<5),flow.text.len(),work);
    let mut view=Flow::default();
    project(&mut job,flow,styles,Some(&mut view),work).await;
    assert_eq!(visible.cells.len(),view.cells.len());
    for (i,&b) in original.iter().enumerate(){assert_eq!(job.original(0,visible.byte(i)as u64).unwrap(),b as i64);}
    assert!(hanging.is_empty());
    for b in found{
        assert_eq!(b.state,BreakState::default());
        assert_eq!(b.after_lookahead,BreakState::default());
        assert!(job.inject(0,b.byte.try_into().unwrap(),b.kind as u32).unwrap());
    }
    while job.restore(0).unwrap()==1 {checkpoint().await;}
    Restored{breaks:export(&mut job),cells_read:job.reads(0).unwrap() as usize}
}
