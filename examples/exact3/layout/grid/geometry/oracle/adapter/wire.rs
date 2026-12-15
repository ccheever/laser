use exact_layout::*;

pub(crate) fn alignment(v: GridAlignment) -> [u32;3] {
    use GridAlignment::*;
    match v {
        Standard(a)=>[0,a as u32,0],
        Safe(a)=>[1,a as u32,1],
        SelfStart{safe}=>[2,0,safe as u32],
        SelfEnd{safe}=>[3,0,safe as u32],
        Left{safe}=>[4,0,safe as u32],
        Right{safe}=>[5,0,safe as u32],
    }
}
pub(crate) fn align(tag:u32) -> AlignSelf {
    use AlignSelf::*;
    [Auto,Normal,Stretch,Start,End,FlexStart,FlexEnd,Center,Baseline,LastBaseline][tag as usize]
}
#[cfg(gd_capture)]
macro_rules! call {
    ($src:expr,$expected:expr) => {{
        let dst=$expected;
        crate::capture::record($src, &dst);
        dst
    }};
}
#[cfg(not(gd_capture))]
macro_rules! call {
    ($src:expr,$expected:expr) => {{
        let mut dst=[0u32;48];
        let count=gd_native::gd_geometry_call($src,&mut dst).unwrap();
        assert!(count>0);
        dst
    }};
}
pub(crate) use call;
