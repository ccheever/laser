fn phase_words(f:&GridFrame,budget:&Budget,held:usize)->[i64;12]{
    let phase=match f.phase{Phase::Initialize=>0,Phase::PrepareRepeat(_)=>1,Phase::Place=>2,Phase::Size(_)=>3,Phase::ReviewInline=>4,Phase::Layout=>5,Phase::Position=>6,Phase::Forward(_,_)=>7,Phase::OutOfFlow=>8,Phase::Publish=>9,Phase::Release=>10};
    let pending=match &f.pending{None=>0,Some(Pending::Contribution(..))=>1,Some(Pending::FitInline(..))=>2,Some(Pending::Layout(..))=>3,Some(Pending::PositionedIntrinsic(_))=>4,Some(Pending::PositionedLayout(_))=>5};
    let (count,oof)=f.placement.as_ref().map_or((0,0),|p|(p.items.len(),p.out_of_flow.len()));
    [phase,pending,budget.remaining as i64,f.index as i64,f.inline_contributions.len() as i64,f.repeat_columns as i64,matches!(f.kind,QuestionKind::Intrinsic(_)) as i64,count as i64,f.laid_out.len() as i64,oof as i64,f.positioned.len() as i64,held as i64]
}

// Observe the actual payload stored at a Rust phase change.
fn transition_sample(f:&GridFrame,event:i64,arg:i64,count:usize,flow:bool) {
    let (phase,index,forward)=match f.phase {
        Phase::PrepareRepeat(a)=>(1,a,false),
        Phase::Place=>(2,0,false),
        Phase::Size(a)=>(3,a,false),
        Phase::ReviewInline=>(4,0,false),
        Phase::Layout=>(5,0,false),
        Phase::Position=>(6,0,false),
        Phase::Forward(n,in_flow)=>(7,n,in_flow),
        Phase::OutOfFlow=>(8,0,false),
        Phase::Publish=>(9,0,false),
        Phase::Release=>(10,0,false),
        Phase::Initialize=>unreachable!(),
    };
    oof::emit(6,&[event,arg,count as i64,flow as i64,f.index as i64],
        &[phase,index as i64,forward as i64,f.index as i64]);
}

// Add independent random table and FIFO traces at the solver boundary.
fn storage_samples() {
    let mut seed=0x31d72bf184a3u64;
    let mut random=|| {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as u32
    };
    for _ in 0..64 {
        let mut table=BTreeMap::new();
        let mut queue=VecDeque::new();
        let mut inputs=Vec::new();
        let mut replies=Vec::new();
        for j in 0..8 {
            let key=(random()%4) as i64;
            let distance=random() as i32 as i64;
            let push=random()&1!=0;
            inputs.extend([key,distance,push as i64]);
            let old=table.entry(key).or_insert(i64::MIN);
            *old=(*old).max(distance);
            replies.push(*old);
            if push {
                queue.push_back(j+1);
                replies.push(0);
            } else {
                replies.push(queue.pop_front().unwrap_or(0));
            }
        }
        oof::emit(7,&inputs,&replies);
    }
}
