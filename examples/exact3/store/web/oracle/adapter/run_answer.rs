while let Some((key,position))=group.get_mut(asked) {
    #[cfg(test)]
    let past=defect==Defect::ReadPastDelete;
    #[cfg(not(test))]
    let past=false;
    let op=k::sw_run_answer(key,candidate,block.length,value.is_none(),past).unwrap();
    if op==0{break}
    asked+=1;
    match op {
        1=>continue,
        2=>(),
        3=>{
            #[cfg(feature="observe")]
            let _part=span(Part::Buffer);
            answers[*position]=Some(value.unwrap().to_vec());
        }
        4=>{
            let start=at+candidate.len();
            whole=Some(start..start+value.unwrap().len());
            continue
        }
        _=>unreachable!()
    }
    #[cfg(unix)]
    let pointed=at&TAG!=0;
    #[cfg(not(unix))]
    let pointed=false;
    *position=k::sw_run_answered(*position as u64,HELD as u64,pointed).unwrap() as usize;
}
