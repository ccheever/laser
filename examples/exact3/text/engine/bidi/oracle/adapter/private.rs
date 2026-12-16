#[cfg(test)]
struct Visible {text:String}
#[cfg(test)]
struct BreakInput {visible:Visible,original:Vec<usize>,cells_visited:usize}
#[cfg(test)]
async fn project_break_input(flow:&Flow,styles:&[TextStyle],newline:bool,work:&mut Work)->BreakInput{
    let mut job=open(Default::default(),1|((newline as u32)<<3),flow.text.len(),work);
    project(&mut job,flow,styles,true,work).await;
    let (text,_)=projected_text(&mut job,flow.text.len());
    let original=text.char_indices().map(|(i,_)|i).chain([text.len()]).map(|i|job.original(0,i as u64).unwrap() as usize).collect();
    let visible=Visible{text};
    BreakInput{visible,original,cells_visited:job.visits(0).unwrap() as usize}
}
#[cfg(test)]
struct Restored {breaks:Vec<CssBreak>,cells_read:usize}
#[cfg(test)]
async fn restore_breaks(found:Vec<CssBreak>,visible:&Visible,original:&[usize],flow:&Flow,styles:&[TextStyle],
    hanging:&[usize],flags:[bool;4],work:&mut Work)->Restored{
    let [both,end,spaces,separated]=flags;
    let mut job=open(Default::default(),1|((both as u32)<<1)|((end as u32)<<2)|((spaces as u32)<<4)|((separated as u32)<<5),flow.text.len(),work);
    project(&mut job,flow,styles,true,work).await;
    let (view,_)=projected_text(&mut job,flow.text.len());
    assert_eq!(visible.text,view);
    for (b,i) in original.iter().zip(view.char_indices().map(|(i,_)|i).chain([view.len()])) {
        assert_eq!(job.original(0,i as u64).unwrap(),*b as i64);
    }
    assert!(hanging.is_empty());
    for b in found{
        assert_eq!(b.state,BreakState::default());
        assert_eq!(b.after_lookahead,BreakState::default());
        assert!(job.inject(0,b.byte.try_into().unwrap(),b.kind as u32).unwrap());
    }
    loop {match job.restore(0).unwrap(){0=>break,1=>checkpoint().await,_=>panic!("restore refused")}}
    Restored{breaks:export(&mut job),cells_read:job.reads(0).unwrap() as usize}
}
