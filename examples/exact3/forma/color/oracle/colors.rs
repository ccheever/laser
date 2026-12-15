fn color_views(f:&fold::Folded){
    let data=cfold(f);
    row(16,&data,&[],f.css().as_bytes());
    for dark in [false,true] {
        let mut out=vec![];
        match f.side(dark){
            Err(_)=>u(&mut out,1),
            Ok(h)=>{
                u(&mut out,0);chalf(&mut out,h);
                let half=&out[4..];
                let mut wide=vec![];cwide(&mut wide,h.wide());row(11,half,&[],&wide);
                row(12,half,&[],h.css().as_bytes());row(13,half,&[],h.clip().as_bytes());
            }
        }
        row(14+dark as u32,&data,&[],&out);
    }
}
fn colors(){
    use exact_color::{Parsed,Rgba8,Space,Wide};
    use fold::{Folded as F,Host as H,Half};
    let mut seed=943u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>24) as u8};
    let mut halves=vec![];
    for a in [0.,-0.,0.1,0.5,1.,1.2,-0.2,0.49999999999999994]{
        let c=Rgba8{r:next(),g:next(),b:next(),a};
        let mut data=vec![];cpixel(&mut data,c);
        let h=Half::legacy(c);
        let mut out=vec![];chalf(&mut out,h);row(10,&data,&[],&out);
        halves.push(h)
    }
    let literals=include!("../inputs/color_literals.rs");
    for s in &literals {
        match exact_color::parse(s){
            Some(Parsed::Legacy(c,w))=>halves.push(Half::Legacy(c,w)),
            Some(Parsed::Wide(w))=>halves.push(Half::Wide(w)),
            _=>{}
        }
    }
    for space in [Space::Oklch,Space::Lch,Space::Oklab,Space::DisplayP3,Space::Srgb,Space::Rec2100Pq,Space::Rec2100Hlg,Space::Rec2100Linear]{
        halves.push(Half::Wide(Wide{space,c:[0.55,-0.1,180.],alpha:0.3,missing:[false;4]}));
        halves.push(Half::Wide(Wide{space,c:[0.2,0.,-0.0],alpha:1.,missing:[true,false,false,true]}));
    }
    for pair in halves.windows(2) {color_views(&F::Pair(pair[0],pair[1]));}
    color_views(&F::One(halves[0]));
    color_views(&F::One(Half::Wide(Wide{space:Space::Srgb,c:[f64::INFINITY,0.4,0.7],alpha:0.6,missing:[false;4]})));
    for space in [Space::Hsl,Space::Hwb,Space::Oklch] {
        color_views(&F::One(Half::Wide(Wide{space,c:[231.,65.,40.],alpha:0.7,missing:[false;4]})));
    }
    color_views(&F::Host(H::Role("Canvas".into())));
    color_views(&F::Host(H::Platform("native".into(),["left".into(),"right".into()])));
}
