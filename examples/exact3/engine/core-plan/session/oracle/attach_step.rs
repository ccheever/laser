use exact_core_plan::WINDOWS;
#[derive(Clone,Copy)]
enum CoreFault {InvalidPlan,Refused}
#[derive(Clone,Copy)]
struct Tree {attach:fn(&mut Turn,u64)->Result<(),CoreFault>}
#[derive(Clone,Copy)]
struct Region {tree:Tree,kept:Option<()>}
struct Links {regions:Option<Region>}
struct Turn {fail:bool,attached:Option<u64>}
fn attach(turn:&mut Turn,owner:u64)->Result<(),CoreFault>{
    turn.attached=Some(owner);
    if turn.fail {Err(CoreFault::Refused)}else{Ok(())}
}
fn original<const SELECT:u32>(flags:u32,node:u32,cut:usize,turn:&mut Turn)->Result<(u64,u64),CoreFault>{
    let links=Links{regions:(flags&2!=0).then_some(Region{tree:Tree{attach},kept:(flags&8!=0).then_some(())})};
    let order=[0,1,2,if flags&32!=0{1}else{3}];
    let region=Some((node,cut));
    let mut owner=None;
    for (index,site) in [0,0x100000007u64,0xabcdef0123456789,u64::MAX].into_iter().enumerate(){
        include!("original_attach_loop.rs");
    }
    let windows=(flags&4!=0).then_some(());
    include!("original_attach_finish.rs")
}
pub(super) fn cases(){
    for flags in 0u32..64 {
        for node in 0u32..5 {
            for cut in 0usize..6 {
                let mut turn=Turn{fail:flags&16!=0,attached:None};
                let answer=if flags&1!=0 {original::<WINDOWS>(flags,node,cut,&mut turn)}
                    else {original::<0>(flags,node,cut,&mut turn)};
                let (status,handle)=match answer{
                    Ok(v)=>v,Err(CoreFault::InvalidPlan)=>(8,0),Err(CoreFault::Refused)=>(7,0),
                };
                super::record(&format!("attach_step_{}",flags/8),239,"",&[],&[flags.into(),node.into(),cut as u64],0,
                    &[status,handle,turn.attached.is_some().into(),turn.attached.unwrap_or_default()]);
            }
        }
    }
}
