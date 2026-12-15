fn from_key(x:u64)->NodeKey { NodeKey{index:x as u32,generation:(x>>32) as u32} }
fn from_unit(x:u64)->Option<LayoutUnit> { (x>>32!=0).then(||LayoutUnit::from_raw(x as i32)) }
pub(super) fn from_solver(x:u64)->Solver {
    [Solver::Block,Solver::Flex,Solver::Grid,Solver::Table,Solver::Sticky,Solver::Columns,Solver::Shapes,Solver::Balance][x as usize]
}
fn from_question(q:&[u64])->(Solver,ObservedAnswer) {
    let space=SpaceId(q[2] as u32);
    let fragment=FragmentId(q[9] as u32);
    let a=match q[1] {
        0=>ObservedAnswer::Layout{space,fragment},
        1=>ObservedAnswer::Measure{space,fragment},
        2=>{
            use WritingMode::*;
            let writing=Writing{mode:[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr][(q[4]>>32) as usize],
                direction:[Direction::Ltr,Direction::Rtl][q[4] as u32 as usize]};
            let input=IntrinsicInput{epoch:Epoch(q[2]),env:EnvRevision(q[3]),writing,
                percent_basis:[from_unit(q[5]),from_unit(q[6])],definite_block:from_unit(q[7]),
                ignore_preferred_inline_size:q[8]&1!=0,ignore_inline_bounds:q[8]&2!=0};
            let sizes=MinMaxSizes{min_content:LayoutUnit::from_raw((q[9]>>32) as i32),max_content:LayoutUnit::from_raw(q[9] as i32)};
            ObservedAnswer::Intrinsic(Rc::new(IntrinsicAnswer{input,sizes}))
        }
        _=>unreachable!()
    };
    (from_solver(q[0]),a)
}
pub(super) fn decode(r:&[u64])->ObservedNode {
    ObservedNode {parent:(r[0]!=0).then(||from_key(r[1])),parent_epoch:Epoch(r[2]),parent_run:r[3],run_serial:r[4],
        pending_epoch:Epoch(r[5]),pending_run:r[6],pending_matched:u8::try_from(r[7]).unwrap(),ineligible:r[8]!=0,has_patched_descendant:r[9]!=0,
        questions:r[14..].chunks_exact(10).take(r[10] as usize).map(from_question).collect(),
        standing:r[11] as usize,lost:r[12]!=0,accepted:(r[13]!=0).then(||FragmentId(r[13] as u32))}
}
fn execute(arena:&FragmentArena,ops:&[u64]) {
    for &word in &ops[3..3+ops[2] as usize] {
        let n=word as u32;
        match word>>32 {
            1=>arena.retain_space(SpaceId(n)),
            2=>arena.retain(FragmentId(n)),
            3=>arena.release_space(SpaceId(n)),
            4=>arena.release(FragmentId(n)),
            _=>unreachable!(),
        }
    }
}
pub(super) fn life(o:&ObservedNode,arena:&FragmentArena,mode:u32)->ObservedNode {
    let mut r=row(Some(o));
    let mut ops=[0;19];
    assert!(observe_k::la_obs_lifetime(&mut r,&mut ops,mode).unwrap());
    execute(arena,&ops);
    decode(&r)
}
pub(super) fn edge(a:&ObservedAnswer,arena:&FragmentArena,mode:u32) {
    let mut r=[0;74];
    r[14..24].copy_from_slice(&question(Solver::Block,a));
    let mut ops=[0;19];
    assert!(observe_k::la_obs_lifetime(&mut r,&mut ops,mode).unwrap());
    execute(arena,&ops);
}
pub(super) fn record<T:LayoutTree>(job:&mut LayoutJob<T>,caller:Option<(NodeKey,Solver,Epoch,u64)>,
        node:NodeKey,solver:Solver,kind:CacheInput,answer:FrameAnswer,node_run:Option<u64>,force:bool) {
    let e=event(job,caller,node,solver,kind,answer,node_run,force);
    let mut r=row(job.state.caches.observation(&node));
    let before=r;
    let mut ops=[0;19];
    let record=if force {observe_k::la_layout_job_record_observation_inner} else {observe_k::la_layout_job_record_observation};
    assert!(record(&mut r,&e,&mut ops).unwrap());
    match ops[0] {
        1=>job.save_observed_for_txn(node),
        2=>job.state.txn.undo.push(TxnUndo::ObservedHeader{key:node,parent_epoch:Epoch(before[2]),parent_run:before[3]}),
        0 if before==r=>return,
        0=>(),
        _=>unreachable!(),
    }
    job.state.pass_serial=ops[1];
    execute(job.arena(),&ops);
    job.state.caches.cache_for(&job.state.arena,node).observed=Some(Box::new(decode(&r)));
}

fn debug(tag:u64,a:u64,b:u64,input:&str,sizes:&str)->String {
    let mut bytes=vec![0;input.len()+sizes.len()+96];
    let n=observe_k::la_obs_debug(tag,a,b,input.as_bytes(),sizes.as_bytes(),&mut bytes).unwrap();
    let len=usize::try_from(n).unwrap();
    assert!(len>0 && len<=bytes.len());
    bytes.truncate(len);
    String::from_utf8(bytes).unwrap()
}
pub(super) fn parent_text(parent:Option<NodeKey>)->String {
    debug(3+u64::from(parent.is_some()),parent.map_or(0,key),0,"","")
}
pub(super) fn answer_text(answer:&ObservedAnswer)->String {
    let q=question(Solver::Block,answer);
    if let ObservedAnswer::Intrinsic(x)=answer {
        debug(q[1],0,0,&format!("{:?}",x.input),&format!("{:?}",x.sizes))
    } else {
        debug(q[1],q[2],q[9],"","")
    }
}
