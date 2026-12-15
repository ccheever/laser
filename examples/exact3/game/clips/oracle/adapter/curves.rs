use crate::{Key,Kind,Interp,Seeded,UNSEEDED};
use crate::laser_lane as k;

fn result(r:k::GcxValue)->[f32;4] { [r.x,r.y,r.z,r.w] }

pub fn sample(kind:Kind,len:usize,key:impl FnMut(usize)->Key,position:u64)->Option<([f32;4],bool)> {
    read(kind,len,key,position,UNSEEDED)
}
pub(crate) fn read(kind:Kind,len:usize,mut key:impl FnMut(usize)->Key,position:u64,seed:Seeded)->Option<([f32;4],bool)>{
    let n=len as u64;
    let mut window=k::gcx_first(n).unwrap();
    let mut left=None;
    loop {
        if window.action==5 {return None;}
        let item=key(usize::try_from(window.index).expect("invalid key index"));
        let tag=match item.interp {Interp::Step=>0,Interp::Linear=>1,Interp::Cubic{..}=>2};
        if window.action==1 {left=Some((item,tag));}
        window=k::gcx_next(&window,n,position,item.tick,tag).unwrap();
        if window.action==3 {
            let r=k::gcx_hold(&item.value,tag).unwrap();
            return r.ok.then_some((result(r),r.steps));
        }
        if window.action==4 {
            let (a,interp)=left.unwrap();
            let mut lanes=[0.;16];
            lanes[..4].copy_from_slice(&a.value);
            lanes[4..8].copy_from_slice(&item.value);
            if let Interp::Cubic{out,into}=a.interp {
                lanes[8..12].copy_from_slice(&out);
                lanes[12..].copy_from_slice(&into);
            }
            let r=k::gcx_interpolate(kind as u32,interp,a.tick,item.tick,position,&lanes,crate::seeded!(seed,CubicIgnoresTangents)).unwrap();
            return r.ok.then_some((result(r),r.steps));
        }
    }
}
pub fn blend(kind:Kind,values:&[([f32;4],f32,bool)])->Option<[f32;4]> {
    weighted(kind,values,UNSEEDED)
}
pub(crate) fn weighted(kind:Kind,values:&[([f32;4],f32,bool)],seed:Seeded)->Option<[f32;4]>{
    let mut lanes=[0.;16];
    let mut weights=[0.;4];
    let mut steps=[0;4];
    for (i,(v,w,step)) in values.iter().take(4).enumerate() {
        lanes[4*i..4*i+4].copy_from_slice(v);
        weights[i]=*w;
        steps[i]=*step as u8;
    }
    let n=values.len().min(4);
    #[cfg(debug_assertions)]
    let code=seed as u32;
    #[cfg(not(debug_assertions))]
    let code=0;
    let r=k::gcx_curve_blend(kind as u32,&lanes[..4*n],&weights[..n],&steps[..n],code).unwrap();
    r.ok.then_some(result(r))
}
