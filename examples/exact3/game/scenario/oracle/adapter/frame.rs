// Public fields are editable, so borrow them afresh on every display.
fn frame(report:&Report)->Vec<u8>{
    let s=report.summary;
    let facts=[report.opened_at.0,report.stopped_at.0,report.stopping_save.len() as u64,
        s.passed as u64,s.failed as u64,s.refused as u64,s.unverified as u64];
    let refusal=report.outcome().refusal();
    let mut store=Vec::new();
    let mut index=[0;2];
    fn write(store:&mut Vec<u8>,mut op:impl FnMut(&mut [u8])->u32){
        let n=op(store);
        assert_ne!(n,u32::MAX);
        if n as usize>store.len(){
            store.resize(n as usize,0);
            assert_eq!(op(store),n);
        }
    }
    write(&mut store,|out|scenario_k::sc_begin_report(&facts,refusal.is_some(),report.name().as_bytes(),
        refusal.unwrap_or("").as_bytes(),report.lines.len().try_into().unwrap(),out,&mut index).unwrap());
    for line in &report.lines{
        write(&mut store,|out|scenario_k::sc_publish(line.status as u32,line.position as u64,
            line.text.as_bytes(),line.seen.as_bytes(),out,&mut index).unwrap());
    }
    for why in &report.refusal_details{
        write(&mut store,|out|scenario_k::sc_publish(4,0,why.as_bytes(),&[],out,&mut index).unwrap());
    }
    assert_eq!(index,[u32::try_from(store.len()).expect("length exceeds field width"),0]);
    store
}
