fn same_float(want:f64,bits:u64)->bool{
    if want.is_nan(){ f64::from_bits(bits).is_nan() }else{ want.to_bits()==bits }
}
fn main(){
    let edge=[0.0,-0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),
        f64::from_bits(0xfff8000000000001),f64::from_bits(0x8000000000000001),f64::MAX];
    let edge32=[0f32,-0.0,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        f32::from_bits(0xffc00001),f32::from_bits(0x80000001),f32::MAX];
    let mut x=89u64;
    let mut next=||{x=x.wrapping_mul(6364136223846793005).wrapping_add(1);x};
    for case in 0..1_000_000 {
        let v=|off:usize,bits:u64| if case<edge.len(){edge[(case+off)%edge.len()]}else{f64::from_bits(bits)};
        let (a,b,scale)=(v(0,next()),v(1,next()),v(2,next()));
        let line=|off:usize,v:f64|if case<edge32.len(){edge32[(case+off)%edge32.len()]}else{v as f32};
        let (lx,ly)=(line(0,a),line(1,b));
        for (delta,pixels) in [(MouseScrollDelta::LineDelta(lx,ly),false),
                                 (MouseScrollDelta::PixelDelta(Point{x:a,y:b}),true)] {
            let (x,y)=if pixels{(a,b)}else{(f64::from(lx),f64::from(ly))};
            let Capture::Wheel([dx,dy],step)=wheel(delta,scale) else{unreachable!()};
            let mut actual=[0;3];
            assert!(native::gn_wheel(x.to_bits(),y.to_bits(),pixels,scale.to_bits(),&mut actual).unwrap());
            for (expect,bits) in [dx,dy,step].into_iter().zip(actual) {
                assert!(same_float(expect,bits),"wheel {case} {a:?} {b:?} {scale:?}");
            }
        }
        let rect:[f32;4]=std::array::from_fn(|i| if case<edge32.len(){edge32[(case+i)%edge32.len()]}else{f32::from_bits(next() as u32)});
        let [l,t,r,b]=rect;
        let (vw,vh)=(100f32,200f32);
        // VISIBLE
        assert_eq!(native::gn_visible(100,200,&rect.map(f32::to_bits)).unwrap(),on_screen,"{case} {rect:?}");
        if case<100_000 {
            let n=if case<512 {case} else {next()as usize%20};
            let mut all:Vec<f64>=(0..n).map(|i|if i<edge.len(){edge[i]}else{f64::from_bits(next())}).collect();
            let raw=all.iter().copied().map(f64::to_bits).collect::<Vec<_>>();
            let mut actual=[0;5];
            assert!(native::gn_quantiles(&raw,&mut vec![0;n],&mut vec![0;n],&mut actual).unwrap());
            // QUANTILES
            for (want,bits) in [low,median,high,p99,max].into_iter().zip(actual){
                assert!(same_float(want,bits),"case {case} {raw:?} {want:?} {bits:x}");
            }
        }
    }
    println!("2000000 wheel cases, 1000000 rectangles, 100000 timing series");
}
