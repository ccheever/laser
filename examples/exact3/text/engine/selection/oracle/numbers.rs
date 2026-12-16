// Probe private arithmetic on the same target and build profile as the oracle.
#[test]
fn selection_numbers() {
    use engine_k as k;
    let count:usize=std::env::var("TE_COUNT").unwrap().parse().unwrap();
    let mut seed=0xbe74678a9152536fu64;
    let special=[-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-f64::from_bits(1),1.,-1.];
    let small=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1),1.,-1.];
    let mut h=SpacedHyphen{cell:1,end:3,width:0.,glyphs:shaping::empty_run(FontId(0)),following:Following::WithinText};
    let mut total=0;
    for i in 0..count {
        let mut row=[0.;10];
        for (j,v) in row.iter_mut().enumerate() {
            seed^=seed<<13; seed^=seed>>7; seed^=seed<<17;
            *v=if i<90 && i/9==j {special[i%9]}
                else {((seed as i32)%100003)as f64/128.};
        }
        let [a,b,c,d,e,f,g,j,m,w]=row;
        macro_rules! bits {
            ($x:expr,$y:expr)=>{{
                let (got,want): (f64,f64)=($x,$y);
                if !got.is_nan() || !want.is_nan() {
                    assert_eq!(got.to_bits(),want.to_bits(),"{} case {i} {row:?}",stringify!($x));
                }
            }}
        }
        h.width=w;
        let expected=te_width(a,b,&[c,d,e,0.],&[0.,0.,f,g],&[0.,0.,j,m],true,Some(&h)).unwrap();
        bits!(k::te_offer(&row,true,true,cfg!(target_arch="aarch64")).unwrap(),expected);
        bits!(k::te_selection_advance(a,b,c).unwrap(),(a+(c-b))-a);
        bits!(k::te_selection_total(a,b).unwrap(),a+b);
        bits!(k::te_intrinsic_grow(a,b,c,cfg!(target_arch="aarch64")).unwrap(),a.max(b+c));
        let band=k::te_selection_band(64,128,256,a,true,true,true,false).unwrap();
        bits!(band.origin,1.+a); bits!(band.tab,2.+a); bits!(band.width,1.-a);
        let mut floats=[a as f32,b as f32,c as f32];
        if i<27 {floats[i/9]=small[i%9];}
        let [x,y,z]=floats;
        bits!(k::te_selection_height(false,0,x,y,z).unwrap(),x as f64+y as f64+z as f64);
        let mut pen=k::TeSelectionPen{x:a,..Default::default()};
        assert_eq!(k::te_intrinsic_glyph(&mut pen,1,0,0,x,true,false,0,0,false).unwrap(),1);
        bits!(pen.advance,0f64+x as f64);
        let through=a+(b-c);
        assert_eq!(k::te_selection_closing(2,1,true,e,true,true,0,1,a,b,c,d).unwrap(),
            !(e<=0.) && through-e<=d && through>d,"closing {i} {row:?}");
        assert_eq!(k::te_selection_wrap(0,3,true,true,true,true,true,true,true,0,1,a,b,c,d).unwrap(),fits(a-(b-c),d));
        assert_eq!(k::te_shows(1,a,b).unwrap(),Following::HangingItem.shows(a,b));
        assert_eq!(k::te_displace(0,2,false,a,b,c,d).unwrap(),fits(a,d)&&!fits(a+(c-b),d));
        let ext=k::TeSpacedHyphen{cell:1,end:3,width_bits:e.to_bits(),following:2,glyphs:0};
        let unit=|x| LayoutUnit::saturating_from_f64(x,Rounding::NearestAway);
        let value=k::te_selection_unit(a,3).unwrap();
        assert_eq!(value.diagnostic==0,unit(a).is_ok());
        if let Ok(u)=unit(a) { assert_eq!(value.raw,u.raw()); }
        let tab=TabStop{interval:b,minimum:c};
        let actual=k::te_tab_advance(a,b,c).unwrap();
        match std::panic::catch_unwind(||tab.te_libm_advance(a)) {
            Ok(expected)=>bits!(actual,expected),
            Err(_)=>assert!(actual.is_nan(),"tab panic {i} {row:?}"),
        }
        let x=a+(b-c+d);
        let mut cursor=k::TeMeasure{x_bits:a.to_bits(),..Default::default()};
        let tab=TabStop{interval:f,minimum:g};
        let result=k::te_measure_tab(&mut cursor,0,1,true,b,c,d,e,f,g).unwrap();
        match std::panic::catch_unwind(||tab.te_libm_advance(x)) {
            Ok(advance)=>{
                assert_eq!(result,2,"tab {i} {row:?}");
                bits!(f64::from_bits(cursor.x_bits),x+(advance+e));
            }
            Err(_)=>{
                assert_eq!((result,cursor.settled,cursor.next_tab),(4,0,0));
                bits!(f64::from_bits(cursor.x_bits),x);
            }
        }
        if let Ok(rounded)=LayoutUnit::saturating_from_f64(a,Rounding::Ceil) {
            let typed=if fits(a,0.) {rounded.min(LayoutUnit::ZERO)}else{rounded};
            let request=k::te_intrinsic_used(a,true,false,0).unwrap();
            assert_eq!((request.raw,request.minimum),(typed.raw(),(typed==rounded)as u32));
            assert_eq!(k::te_selection_probe(a,2).unwrap(),rounded.raw().max(2));
        } else {
            assert_eq!(k::te_intrinsic_used(a,true,false,0).unwrap().minimum,2);
            assert_eq!(k::te_selection_probe(a,2).unwrap(),0);
        }
        let save=libm::ceil((c-a)*64.-(b-a)*64.)==1. &&
                 libm::ceil((c-a)*64.)-libm::ceil((b-a)*64.)<1.;
        assert_eq!(k::te_minimum_width(1,0,2,0,2,0,false,false,a,b,c).unwrap(),if save{0}else{1});
        let result=k::te_extension(&ext,a,b,c,d,0,0,3,5).unwrap();
        let visible=fits(a,b)&&!fits(a+d-c,b);
        if let Ok(width)=unit(e) {
            assert_eq!(result.present,visible as u32);
            if visible {assert_eq!((result.advance,result.gap),(width.raw(),width.raw()));}
        } else { assert_eq!(result.present,if visible{2}else{0}); }
        assert_eq!(k::te_selection_painted(&mut k::te_selection_refit(2).unwrap(),0,a,b).unwrap(),
            if fits(a,b){4}else{1});
        total+=1;
    }
    for x in [0f64,-0.] { for y in [0f64,-0.] {
        let (x,y)=(std::hint::black_box(x),std::hint::black_box(y));
        assert_eq!(k::te_intrinsic_grow(x,y,y,cfg!(target_arch="aarch64")).unwrap().to_bits(),x.max(y).to_bits(),"{x} {y}");
    }}
    println!("TE_NUMBERS {total}");
}
