use crate::k;
use crate::bridge::{put,span};
use exact_sdui_wire::{SeriesPoint,NumFmt};

impl ChartMark {
    pub fn from_u8(v:u8)->Option<Self> {
        use ChartMark::*;
        [Line,Bar,Area,Scatter,Pie,Sparkline].get(k::sh_mark(v.into()).unwrap() as usize).copied()
    }
}
impl ChartVectorLowering {
    pub fn scrub_lookup(&self,pointer_x:f32)->Option<&ChartHitTarget> {
        scrub_nearest(&self.hit_targets,pointer_x)
    }
}
pub fn scrub_nearest(targets:&[ChartHitTarget],pointer_x:f32)->Option<&ChartHitTarget> {
    let x:Vec<_>=targets.iter().map(|t|t.x).collect();
    targets.get(k::sh_scrub(&x,pointer_x).unwrap() as usize)
}
pub fn encode_base64(bytes:&[u8])->String {
    let capacity=bytes.len().div_ceil(3).checked_mul(4).unwrap();
    crate::bridge::count(capacity).expect("base64 exceeds the K slice range");
    let mut b=vec![0;capacity];
    let size=k::sh_base64(bytes,&mut b).unwrap();
    assert_eq!(size as usize,b.len());
    String::from_utf8(b).unwrap()
}
pub fn encode_hit_targets_wire(targets:&[ChartHitTarget])->String {
    crate::bridge::count(targets.len().checked_mul(7).unwrap()).expect("target tape exceeds the K slice range");
    let mut labels=vec![];
    let mut t=vec![];
    for x in targets {
        t.extend([x.x.to_bits() as u64,x.y.to_bits() as u64,x.series_idx as u64,x.point_idx as u64,
                  x.raw_x.to_bits(),x.raw_y.to_bits(),put(&mut labels,x.label.as_bytes())]);
    }
    crate::bridge::extent(labels.len(),120*targets.len()).expect("hit text exceeds the K slice range");
    let mut buf=vec![0;labels.len()+120*targets.len()];
    let answer=k::sh_hits(&t,&labels,&mut buf).unwrap();
    assert_eq!(answer as u32,0);
    buf.truncate((answer>>32) as usize);
    String::from_utf8(buf).unwrap()
}
pub fn lower_chart(mark:ChartMark,series:u16,name:&str,points:&[SeriesPoint],fmt:NumFmt,w:f32,h:f32)->Result<ChartVectorLowering,String>{
    let raw:Vec<_>=points.iter().flat_map(|p|[p.x.to_bits(),p.y.to_bits()]).collect();
    let mut m=[0;18];
    let mut t=[0;840];
    let mut b=vec![0;81920];
    let mut wire=vec![0;65536];
    let result=k::sh_lower_chart(cfg!(target_arch="aarch64"),mark as _,series as _,name.as_bytes(),&raw,fmt as _,w,h,&mut m,&mut t,&mut b,&mut wire).unwrap();
    if result as u32!=0 {
        let n=k::sh_chart_error(result,&mut b).unwrap();
        return Err(String::from_utf8(b[..n as usize].to_vec()).unwrap())
    }
    wire.truncate((result>>32) as usize);
    let f=|x:u64|f32::from_bits(x as u32);
    let text=|s|String::from_utf8(span(&b,s).to_vec()).unwrap();
    let hit_targets:Vec<_>=t.chunks_exact(7).take(m[9] as usize).map(|a|ChartHitTarget{
        x:f(a[0]),y:f(a[1]),series_idx:a[2] as _,point_idx:a[3] as _,
        raw_x:f64::from_bits(a[4]),raw_y:f64::from_bits(a[5]),label:text(a[6]),
    }).collect();
    let ticks=|i:usize|(0..m[17] as usize).map(|j|text(m[i+j])).collect();
    Ok(ChartVectorLowering{
        mark,wire_b64:encode_base64(&wire),wire,
        flags:m[0] as _,fill_role:m[1] as _,stroke_role:m[2] as _,grad_top:m[3] as _,grad_bottom:m[4] as _,
        x_min:f(m[5]),x_max:f(m[6]),y_min:f(m[7]),y_max:f(m[8]),
        hit_targets_wire:encode_hit_targets_wire(&hit_targets),hit_targets,x_ticks:ticks(10),y_ticks:ticks(13),
        legend:(0..m[17].min(1)).map(|_|text(m[16])).collect(),
    })
}
