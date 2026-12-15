use exact_engine_api::{ViewportSample, ViewportFold, SafeAreaInsets, LayoutRegions, SegmentRect};

pub fn edges(e:SafeAreaInsets)->[u32;4] { [e.top,e.right,e.bottom,e.left].map(f32::to_bits) }
pub fn insets(d:&[u32])->SafeAreaInsets {
    let [top,right,bottom,left]=std::array::from_fn(|i| f32::from_bits(d[i]));
    SafeAreaInsets{top,right,bottom,left}
}
pub fn pack(s:ViewportSample)->[u32;55] {
    let f=s.fold;
    let mut w=[0;55];
    w[..10].copy_from_slice(&[f.posture as _,f.cols as _,f.rows as _,f.segment_count as _,
        s.regions.present as _,f.separating as _,s.preferences,s.width.to_bits(),s.height.to_bits(),s.font.to_bits()]);
    w[10..14].copy_from_slice(&edges(s.safe_area));
    w[14]=s.keyboard_height.to_bits();
    for (dst,e) in w[15..35].chunks_exact_mut(4).zip(s.regions.edges) {
        dst.copy_from_slice(&e.map(f32::to_bits));
    }
    w[35..39].copy_from_slice(&[f.hinge_x,f.hinge_w,f.hinge_y,f.hinge_h].map(f32::to_bits));
    for (dst,r) in w[39..].chunks_exact_mut(4).zip(f.segments) {
        dst.copy_from_slice(&[r.x,r.y,r.width,r.height].map(f32::to_bits));
    }
    w
}
pub fn unpack(w:&[u32])->ViewportSample {
    let p=|i:usize|f32::from_bits(w[i]);
    ViewportSample{
        width:p(7),height:p(8),font:p(9),safe_area:insets(&w[10..14]),keyboard_height:p(14),
        regions:LayoutRegions{present:w[4]!=0,edges:std::array::from_fn(|i| std::array::from_fn(|j|p(15+i*4+j)))},
        preferences:w[6],fold:ViewportFold{
            posture:w[0] as _,cols:w[1] as _,rows:w[2] as _,segment_count:w[3] as _,
            separating:w[5]!=0,hinge_x:p(35),hinge_w:p(36),hinge_y:p(37),hinge_h:p(38),
            segments:std::array::from_fn(|i|{let a=39+i*4;SegmentRect::new(p(a),p(a+1),p(a+2),p(a+3))})
        }
    }
}
