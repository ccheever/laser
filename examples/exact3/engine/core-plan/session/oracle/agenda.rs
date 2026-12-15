// The pre-guard pass drains an ordered set, accumulating deferrals
// in a separate vector. Candidate writes can wake a reader again.
fn agenda_cases(plan:&Plan) {
    use std::collections::BTreeSet;
    let trace="agenda";
    let _session=launch(trace,plan,0.,true).unwrap();
    let mut pending=BTreeSet::<u64>::new();
    let mut postponed=Vec::<u64>::new();
    record(trace,103,"",&[],&[132],0,&[]);
    let offer=|set:&mut BTreeSet<u64>,rows:&[u64]| {
        set.extend(rows);
        record(trace,104,"",rows,&[],0,&[]);
    };
    let take=|set:&mut BTreeSet<u64>| {
        let next=set.pop_first();
        record(trace,105,"",&[],&[],0,&[next.unwrap_or(u64::MAX)]);
        next
    };
    assert!(take(&mut pending).is_none());
    offer(&mut pending,&[64,11,101,0,31,32,63,131,65,66,100,32,0,99,1,67,49,102]);
    for i in 0..4 {
        let id=take(&mut pending).unwrap();
        postponed.push(id);
        record(trace,106,"",&[id],&[],0,&[]);
        if i==1 {offer(&mut pending,&[0,1,2,3,101,100,99]);}
    }
    while let Some(id)=take(&mut pending) {
        if id%2==1 {
            postponed.push(id);
            record(trace,106,"",&[id],&[],0,&[]);
        }
    }
    pending.extend(postponed);
    record(trace,107,"",&[],&[],0,&[]);
    offer(&mut pending,&[131,0,31,32,64,126,126,127,128]);
    for _ in 0..3 { take(&mut pending).unwrap(); }
    offer(&mut pending,&[0,65,20,127,128,63]);
    while take(&mut pending).is_some() {}
    record(trace,108,"",&[],&[],0,&[]);
    for n in [0,1,31,32,33,64,65,128,129] {
        record(trace,103,"",&[],&[n],0,&[]);
        assert!(take(&mut pending).is_none());
        if n>0 {offer(&mut pending,&[n-1,n-1,0]);}
        record(trace,108,"",&[],&[],0,&[]);
        pending.clear();
    }
}
