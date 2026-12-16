use crate::laser_lane as k;

pub(crate) fn travel<'f>(
    clip: &Clip, run: &mut Run, t: u128, (ahead,mode): (bool,Mode),
    mut crossed: Option<&mut (dyn FnMut(u32) + 'f)>, seeded: Seeded,
) -> Vec3 {
    let initial=run.pos;
    let mut w=k::gcx_walk(initial,t as u64,(t>>64) as u64,run.back,run.crossed,seeded!(seeded,Recrosses)).unwrap();
    let mut moved=k::GcxDelta::default();
    let n=u32::try_from(clip.markers().len()).expect("marker count");
    let skip=seeded!(seeded,RootSkipsWrap);
    while w.active {
        w=k::gcx_stretch(&w,clip.end(),mode as u32,ahead,seeded!(seeded,SeamTwice)).unwrap();
        if let Some(out)=crossed.as_deref_mut() {
            let mut e=k::gcx_emit_begin(n).unwrap();
            while e.action!=3 {
                let tick=match e.action {
                    0|1=>clip.markers()[e.index as usize].tick,
                    2=>{out(e.index);0}
                    _=>unreachable!(),
                };
                e=k::gcx_emit_next(&e,&w,n,tick).unwrap();
            }
        }
        if let Some(c)=clip.root() {
            let root=|pos| {
                let [x,y,z,_]=value_at(c,pos,seeded).0;
                k::GcxDelta{x,y,z}
            };
            moved=k::gcx_root_delta(moved,root(if skip {initial}else{w.start}),root(w.finish),skip).unwrap();
        }
    }
    (run.pos,run.back,run.crossed)=(w.pos,w.back,w.crossed);
    Vec3::new(moved.x,moved.y,moved.z)
}
