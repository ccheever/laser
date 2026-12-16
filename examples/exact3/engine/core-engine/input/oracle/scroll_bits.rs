#[path="abi/input.rs"]
#[allow(dead_code)]
mod k;

enum ScrollMotion {Start,End,By(f64),Offset(f64)}
include!("motion.rs");

// Payload and sign are unspecified for a NaN result. All other bit
// patterns, including the two zeros, must agree exactly.
fn bits(v:f64)->u64 {
    if v.is_nan(){f64::NAN.to_bits()}else{v.to_bits()}
}
fn raw(word:u64)->u64 {bits(f64::from_bits(word))}
fn single(word:u32)->u32 {
    if f32::from_bits(word).is_nan(){f32::NAN.to_bits()}else{word}
}

fn main(){
    let ieee_zero=cfg!(target_arch="aarch64");
    for x in [0.0f64,-0.0] {
        for y in [0.0f64,-0.0] {
            let a=std::hint::black_box(x);
            let b=std::hint::black_box(y);
            let mut out=[0;2];
            assert_eq!(k::ce_input_settle(0,3,false,false,a,0.,b,0.,0.,ieee_zero,&mut out).unwrap(),35);
            assert_eq!(out[0],a.min(b).to_bits(),"{a:?}.min({b:?})");
            assert!(k::ce_input_shift(0.,a,b,0.,0.,1.,&mut out).unwrap());
            assert_eq!(out[1],(a+b-0.).max(0.).to_bits(),"({a:?}+{b:?}).max(0)");
        }
    }
    let specials=[-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.,1.,f64::MAX];
    let mut random=0xf712b343a5f273e1u64;
    let mut count=0;
    for i in 0..1_000_000 {
        let mut args=[0.;6];
        for v in &mut args {
            random^=random<<13;
            random^=random>>7;
            random^=random<<17;
            *v=((random as i64)%3_000_000) as f64/64.;
        }
        let index=i%6;
        args[index]=specials[(i/6)%specials.len()];
        let [a,b,c,d,e,f]=args;
        let mut out=[0;6];
        let tag=((i/54)%4) as u32;
        let motion=match tag {0=>ScrollMotion::Start,1=>ScrollMotion::End,2=>ScrollMotion::By(a),_=>ScrollMotion::Offset(a)};
        let next=stock_motion(motion,b,c);
        assert_eq!(bits(k::ce_input_motion(tag,a,b,c).unwrap()),bits(next));
        if c>=0. || !next.is_finite(){
            assert_eq!(k::ce_input_plain_scroll(tag,a,b,c,&mut out).unwrap(),next.is_finite());
            if next.is_finite(){assert_eq!(out[0],next.clamp(0.,c).to_bits());}
        }
        let (offset,maximum)=if f!=e {
            let maximum=(b+c-d).max(0.);
            ((a+(f-e)).clamp(0.,maximum),maximum)
        }else{(a,b)};
        assert!(k::ce_input_shift(a,b,c,d,e,f,&mut out).unwrap());
        assert_eq!([raw(out[0]),raw(out[1])],[bits(offset),bits(maximum)],"{args:?}");
        let horizontal=(i/216)%2==1;
        let expected=if horizontal {[a,0.,c+b,d,c,d]}else{[0.,a,c,d+b,c,d]};
        assert!(k::ce_input_scroll_action(horizontal,a,b,c,d,&mut out).unwrap());
        assert_eq!(out.map(raw),expected.map(bits));
        let extent=(1.0-a).max(0.);
        assert_eq!(k::ce_input_extent(a,b,0,&[64]).unwrap().to_bits(),(extent-b).max(0.).to_bits());
        assert_eq!(k::ce_input_scroll_call(true,true,true,a,b,3,0).unwrap(),if a==b{0}else{33});
        if c>=0. || !a.is_finite() {
            let result=k::ce_input_window(a,b,c,false,true,true,true,false,false,true,&mut out).unwrap();
            if a.is_finite(){
                let at=a.clamp(0.,c);
                assert_eq!(out[0],at.to_bits());
                assert_eq!(result,if at>b{771}else{515});
            }else{assert_eq!(result,0);}
        }
        if c>=0. || tag>=2 {
            let value=match tag{2=>c,3=>a.min(c),_=>b.clamp(0.,c)};
            assert_eq!(k::ce_input_settle(0,tag,false,false,a,b,c,d,e,ieee_zero,&mut out).unwrap(),32+tag);
            assert_eq!(raw(out[0]),bits(value));
        }
        let mut delta=[0;2];
        let narrow=[a as f32,b as f32];
        let finite=narrow.iter().all(|v|v.is_finite());
        assert_eq!(k::ce_input_delta(b"id",a,b,&mut delta).unwrap(),finite);
        if finite {assert_eq!(delta,narrow.map(f32::to_bits));}
        let opacity=if (0.0..=1.0).contains(&a){a as f32}else{f32::NAN};
        assert_eq!(single(k::ce_input_opacity(a.to_bits()).unwrap()),single(opacity.to_bits()));
        let reveal=if narrow[0].is_finite(){(1u64<<32)|u64::from(narrow[0].to_bits())}else{2u64<<32};
        assert_eq!(k::ce_input_reveal(b"",b"",b"",1,a.to_bits()).unwrap(),reveal);
        count+=1;
    }
    println!("{count}");
}
