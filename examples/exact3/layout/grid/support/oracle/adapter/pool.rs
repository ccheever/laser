// The Rust frame still owns these typed slots. Apply the K reset plan in
// field order, with the capacity limits selected by the guard.
pub(crate) fn prepare_grid_frame_for_pool(f:&mut GridFrame)->bool {
    let mut words=Vec::with_capacity(10+f.row_measured.len());
    words.extend([f.refs.count(),f.refs.pending()]);
    words.extend([f.laid_out_held_from,f.laid_out.len(),f.inline_contributions.capacity(),
        f.laid_out.capacity(),f.row_measured.capacity(),f.out_of_flow.capacity(),
        f.positioned.capacity(),0].map(|x|u32::try_from(x).unwrap()));
    words.extend(f.row_measured.iter().map(|x|x.is_some() as u32));
    let mut keep=[0;6];
    let reset=k::gd_prepare_grid_frame_for_pool(&words,&mut keep).unwrap();
    if reset==0 {return false;}
    if reset&1!=0 {f.pending=None;}
    if reset&2!=0 {f.geometry=None;}
    if reset&4!=0 {f.placement=None;}
    if reset&8!=0 {f.lanes=None;}
    if reset&16!=0 {f.axes=[None,None];}
    if reset&32!=0 {f.refs.arena=None;f.refs.holds=None;}
    if reset&64!=0 {f.children=ChildList::default();}
    if reset&128!=0 {
        for list in f.baselines.shared.iter_mut().chain(&mut f.baselines.shared_last) {list.clear();}
    }
    macro_rules! clear {
        ($i:expr,$field:ident)=>{if reset&(256<<$i)!=0 {
            f.$field.clear();
            f.$field.shrink_to(keep[$i] as usize);
        }};
    }
    clear!(0,inline_contributions);
    clear!(1,laid_out);
    clear!(2,row_measured);
    clear!(3,out_of_flow);
    clear!(4,positioned);
    true
}

pub(crate) fn recycle_grid_frame(f:&mut GridFrame,kind:&QuestionKind)->bool {
    let mut values=[u32::MAX;10];
    let mask=k::gd_recycle_grid_frame(&mut values).unwrap();
    if mask&1!=0 {f.kind=kind.clone();}
    f.phase=match values[0] {0=>Phase::Initialize,_=>unreachable!()};
    if mask&2!=0 {f.repeats=Default::default();}
    if mask&4!=0 {f.intrinsic_min=None;}
    f.inline_cursor=values[1] as usize;
    f.row_dependent_columns=values[2]!=0;
    f.reviewed_columns=values[3]!=0;
    f.repeat_columns=values[4]!=0;
    f.repeated_for_intrinsic=values[5]!=0;
    f.index=values[6] as usize;
    f.laid_out_held_from=values[7] as usize;
    if mask&8!=0 {f.baselines.first=None;}
    if mask&16!=0 {f.baselines.last=None;}
    if mask&32!=0 {f.overflow=LayoutRect::default();}
    if mask&64!=0 {f.scroll_content=None;}
    f.measured_block=values[8]!=0;
    if mask&128!=0 {f.lanes=None;}
    true
}
