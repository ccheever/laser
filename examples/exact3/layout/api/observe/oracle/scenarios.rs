#[test]
fn observe_vectors() {
    use crate::job::CacheInput;
    let mut tree=SimpleTree::default();
    let parent=tree.insert(None,BoxStyle::default());
    let mut style=BoxStyle::default();
    style.display=Display::Block;
    let node=tree.insert(Some(parent),style.clone());
    style.display=Display::Inline;
    let inline=tree.insert(Some(parent),style.clone());
    style.position=Position::Absolute;
    let abs=tree.insert(Some(parent),style.clone());
    style.display=Display::Contents;
    let contents=tree.insert(Some(parent),style);
    let mut j=LayoutJob::new(3,1,tree,SolverRegistry::new(|_,_|unreachable!()));
    let space=j.arena().intern_space(&ConstraintSpace::default(),&SubtreeDeps::default());
    let mut ids=Vec::new();
    for i in 0..3 {
        ids.push(j.arena().insert(Fragment{node,index:i,key:(space,Epoch(1)),..Default::default()}));
    }
    let mut seed=151219u32;
    for t in 0..155 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut n=node;
        let mut run=1;
        let mut epoch=1;
        let mut kind=0;
        let mut which=0;
        let mut ps=Solver::Block;
        let mut solver=Solver::Grid;
        let mut force=false;
        let mut serial=None;
        let mut root=false;
        match t {
            0..=11=>{kind=t%3;run=1+t/3; if t==8 {kind=1;} if t==11 {which=1;}}
            12..=21=>{run=0;kind=2;which=t-12;}
            22..=25=>{run=t;kind=1;}
            26=>{epoch=2;force=true;}
            27=>{root=true;}
            28=>{n=parent;}
            29=>{n=node.anonymous_text();}
            30..=34=>{n=[inline,inline,inline,abs,contents][(t-30) as usize];
                ps=[Solver::Block,Solver::Flex,Solver::Grid,Solver::Block,Solver::Block][(t-30) as usize];run=t;}
            35=>{j.state.pass_serial=u64::MAX;which=2;}
            36=>{j.state.bookmarks.keep(&j.state.arena,n,ids[1],409);which=1;}
            37=>{j.state.txn.isolated.insert(n,(ids[0],301));}
            38=>{j.state.bookmarks.remove(&j.state.arena,&n);j.state.txn.isolated.remove(&n);serial=Some(0);}
            39..=47=>{run=t;kind=1; if t==40 {j.begin_txn();}}
            _=>{kind=seed%3;run=(seed>>8)%4;epoch=(seed>>12)%3;which=(seed>>16)%5;
                ps=[Solver::Grid,Solver::Block,Solver::Columns][(seed%3) as usize];
                solver=if seed&32==0 {Solver::Flex}else{Solver::Grid};
                force=seed&16!=0; root=seed%19==0;
                if seed%5==0 {serial=Some(seed as u64);}}
        }
        let caller=(!root).then_some((parent,ps,Epoch(epoch as u64),run as u64));
        let input=IntrinsicInput{epoch:Epoch(which as u64),env:EnvRevision(9),definite_block:Some(LayoutUnit::from_raw(-2)),..Default::default()};
        let k=match kind {0=>CacheInput::Box(CacheKind::Layout,space,Epoch(1)),1=>CacheInput::Box(CacheKind::Measure,space,Epoch(1)),_=>CacheInput::Intrinsic(input)};
        let answer=if kind==2 {FrameAnswer::Intrinsic(MinMaxSizes{min_content:LayoutUnit::from_raw(-8),max_content:LayoutUnit::from_raw(33)})} else {FrameAnswer::Layout(ids[which as usize%3])};
        j.record_observation_inner(caller,n,solver,k,answer,serial,force);
    }
}

#[test]
fn summary_vectors() {
    let u=LayoutUnit::from_raw(-1);
    for mode in 0..7 {
        let mut style=BoxStyle::default();
        style.display=Display::Flex;
        match mode {
            1=>style.display=Display::Block,
            2=>style.leaf_sizing=LeafSizing::Button,
            3=>style.overflow[0]=Overflow::Hidden,
            4=>{style.overflow[1]=Overflow::Clip;style.writing.mode=WritingMode::VerticalRl;}
            5=>style.overflow[1]=Overflow::Auto,
            _=>(),
        }
        let mut a=Fragment::default();
        if mode==6 {a.break_token=Some(BreakTokenId(0));}
        for n in 0..30 {
            let mut b=a.clone();
            match n {
                0=>b.index=1, 1=>b.size.width=u,2=>b.size.height=u,3=>b.overflow.x=u,
                4=>b.overflow.y=u,5=>b.overflow.width=u,6=>b.overflow.height=u,
                7=>b.baselines.first=Some(u),8=>b.baselines.last=Some(u),
                9=>b.padding.top=u,10=>b.padding.right=u,11=>b.padding.bottom=u,12=>b.padding.left=u,
                13=>b.border.top=u,14=>b.border.right=u,15=>b.border.bottom=u,16=>b.border.left=u,
                17=>b.bfc_block_offset=Some(u),18=>b.self_collapsing=true,19=>b.end_margin_strut.positive=u,
                20=>b.end_margin_strut.negative=u,21=>b.exclusions_out=Some(ExclusionSpaceId(0)),
                22=>b.break_token=Some(BreakTokenId(1)),23=>b.proof=HeightProof::Measured,
                24=>b.provisional=Some(EstimateRevision(0)),25=>b.provisional=Some(EstimateRevision(u64::MAX)),
                26=>b.out_of_flow=vec![OutOfFlow::default()].into(),27=>b.node.index=4,28=>b.key.1=Epoch(4),_=>(),
            }
            let _=parent_summary_eq(&style,&a,&b);
        }
        a.out_of_flow=vec![OutOfFlow::default()].into();
        let mut b=a.clone();
        b.out_of_flow[0].static_position.x=u;
        let _=parent_summary_eq(&style,&a,&b);
    }
}

// Same question and answer, different accepted layout, pending prefix, or flags.
#[test]
fn restart_vectors() {
    use crate::job::CacheInput;
    for case in 0..5 {
        let mut tree=SimpleTree::default();
        let parent=tree.insert(None,BoxStyle::default());
        let mut style=BoxStyle::default();
        style.display=Display::Block;
        let node=tree.insert(Some(parent),style);
        let mut j=LayoutJob::new(3,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let spaces:Vec<_>=(0..5).map(|i|j.arena().intern_space(
            &ConstraintSpace{env:EnvRevision(i),..Default::default()},&SubtreeDeps::default())).collect();
        assert_ne!(spaces[1],spaces[2]);
        let ids:Vec<_>=(0..24).map(|index|j.arena().insert(
            Fragment{node,index,key:(spaces[0],Epoch(1)),..Default::default()})).collect();
        let mut ask=|run,space:usize,answer:usize| {
            let (input,value)=if case==4 {
                let x=IntrinsicInput{ignore_preferred_inline_size:space&1!=0,ignore_inline_bounds:space&2!=0,..Default::default()};
                (CacheInput::Intrinsic(x),FrameAnswer::Intrinsic(MinMaxSizes{
                    min_content:LayoutUnit::from_raw(7),max_content:LayoutUnit::from_raw(8)}))
            } else {
                let kind=if case<2 {CacheKind::Layout} else {CacheKind::Measure};
                (CacheInput::Box(kind,spaces[space],Epoch(1)),FrameAnswer::Layout(ids[answer]))
            };
            j.record_observation_inner(Some((parent,Solver::Block,Epoch(3),run)),node,Solver::Block,input,value,None,false);
            row(j.state.caches.observation(&node))
        };
        match case {
            0|1=>{
                ask(4,1,10);
                ask(4,2,10+case);
                let r=ask(5,1,10);
                assert_eq!((r[3],r[7],r[10],r[13]),if case==0 {(4,1,2,(1<<32)|10)} else {(5,0,1,(1<<32)|10)});
            }
            2|3=>{
                ask(4,1,20);
                ask(4,2,21);
                assert_eq!(&ask(7,1,20)[5..8],&[3,7,1]);
                ask(0,3,22);
                if case==3 {assert_eq!(ask(0,4,23)[11],2);}
                let r=ask(7,1,20);
                assert_eq!((r[10],r[11],r[23],r[33]),(2,1,22,20));
            }
            _=>for flags in 0..4 {
                let r=ask(4,flags,0);
                assert_eq!((r[10],r[22+flags*10]),(flags as u64+1,flags as u64));
                assert_eq!(ask(4,flags,0),r);
            }
        }
    }
}

#[test]
fn isolated_serial_vectors() {
    use crate::job::CacheInput;
    for isolated in [9,10] {
        let mut tree=SimpleTree::default();
        let mut style=BoxStyle::default();
        style.display=Display::Block;
        let parent=tree.insert(None,style.clone());
        let node=tree.insert(Some(parent),style);
        let mut j=LayoutJob::new(3,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let spaces:Vec<_>=(0..2).map(|i|j.arena().intern_space(
            &ConstraintSpace{env:EnvRevision(i),..Default::default()},&SubtreeDeps::default())).collect();
        let ids:Vec<_>=(0..11).map(|index|j.arena().insert(
            Fragment{node,index,key:(spaces[1],Epoch(1)),..Default::default()})).collect();
        j.state.pass_serial=40;
        for run in [4,5] {
            if run==5 {j.state.txn.isolated.insert(node,(ids[isolated],77));}
            j.record_observation_inner(Some((parent,Solver::Block,Epoch(3),run)),node,Solver::Block,
                CacheInput::Box(CacheKind::Layout,spaces[1],Epoch(1)),FrameAnswer::Layout(ids[10]),None,false);
            let obs=j.state.caches.observation(&node).unwrap();
            assert_eq!(obs.parent_run,run);
            assert_eq!(obs.run_serial,if run==5 && isolated==10 {77} else {41});
        }
    }
}
