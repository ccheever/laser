use crate::inline::{In,Out,packet};
fn rescan(_f:&MeasuredBlockFrame)->bool{
    #[cfg(all(test,debug_assertions))]
    {return _f.place_excess==Some(place_seed::Excess::Rescan)}
    #[cfg(not(all(test,debug_assertions)))]
    false
}
fn whole(_f:&MeasuredBlockFrame)->bool{
    #[cfg(all(test,debug_assertions))]
    {return _f.place_excess==Some(place_seed::Excess::Whole)}
    #[cfg(not(all(test,debug_assertions)))]
    false
}
fn held_packet(f:&MeasuredBlockFrame,x:Option<&LookAhead>,parent:NodeKey,i:usize,contents:bool)->In{
    packet(&[0,x.is_some() as u32,x.is_some_and(|a|a.found.is_some()) as u32,contents as u32,
        x.is_some_and(|a|a.parent==parent) as u32,0,0,rescan(f) as u32,i as u32,f.after_block as u32,
        f.applies(BlockRule::LastPlaceOpensItsRun) as u32])
}
fn sibling(f:&MeasuredBlockFrame,s:&BoxStyle,boxless:bool,inside:bool,next_only:bool,at:usize)->In{
    packet(&[2,s.display as u32,s.position as u32,s.float as u32,s.clear as u32,
        boxless as u32,inside as u32,0,next_only as u32,at as u32,whole(f) as u32])
}
