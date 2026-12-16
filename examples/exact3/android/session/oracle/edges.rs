include!(env!("ANDROID_BINDINGS"));
include!("zeros.rs");
include!(env!("ANDROID_STOCK_EDGES"));

// NaN payloads vary with the host instruction and constant folding.
fn same32(actual:u32,want:f32)->bool{
    actual==want.to_bits() || (f32::from_bits(actual).is_nan() && want.is_nan())
}
fn same64(actual:f64,want:f64)->bool{
    actual.to_bits()==want.to_bits() || (actual.is_nan() && want.is_nan())
}
fn main(){
    let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let (min,max)=zero_rules();
    // Audit F2. Keep the actual call and both orders of every zero tie.
    for size in [0.0_f32,-0.0] {
        for width in [0.0_f32,-0.0] {
            let m=measure(std::hint::black_box(""),std::hint::black_box(size),std::hint::black_box(width));
            let mut got=[0;3];
            assert!(ffi::and_measure_words(b"",size.to_bits(),width.to_bits(),min,&mut got).unwrap());
            assert_eq!(got,[m.width,m.height,m.baseline].map(f32::to_bits),
                       "measure empty size={size:?} width={width:?} rule={min}");
            let (x,y)=(f64::from(size),f64::from(width));
            assert_eq!(ffi::and_observe(x,y,max).unwrap().to_bits(),
                       observe(std::hint::black_box(x),std::hint::black_box(y)).to_bits());
        }
    }
    let f=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),1.,-1.,f32::MAX,-f32::MAX];
    let d=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),1.,-1.,f64::MAX,-f64::MAX];
    let mut seed=0xca353023ed62924au64;
    let mut next=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let mut n=0;
    for i in 0..limit {
        let mut four=[0.;4];
        for (j,v) in four.iter_mut().enumerate(){
            *v=if i<10000{f[i/10usize.pow(j as u32)%10]}else{f32::from_bits(next() as u32)};
        }
        let [size,width,density,scale]=four;
        let text=["","é","ab\n\0","日🦊","z\t\r\nA"][i/100%5];
        let m=measure(text,size,width);
        let mut result=[0;3];
        assert!(ffi::and_measure_words(text.as_bytes(),size.to_bits(),width.to_bits(),min,&mut result).unwrap());
        let want=[m.width,m.height,m.baseline];
        assert!(result.into_iter().zip(want).all(|(a,b)|same32(a,b)),
                "measure {i} {text:?} {four:?} got {result:?} want {:?}",want.map(f32::to_bits));
        let stock=viewport(size,width,density,scale);
        let ok=ffi::and_viewport(size,width,density,scale,&mut result).unwrap();
        assert_eq!(stock.ok(),ok.then_some(result),"viewport {i} {four:?}");
        let (t,now)=if i<100{(d[i%10],d[i/10])}else{(f64::from_bits(next()),f64::from_bits(next()))};
        assert!(same64(ffi::and_observe(t,now,max).unwrap(),observe(t,now)),"observe {i} {t:?} {now:?}");
        assert!(same64(ffi::and_slop(t).unwrap(),slop(t)),"slop {i} {t:?}");
        n+=1;
    }
    println!("{{\"measure\":{n},\"viewport\":{n},\"observe\":{n},\"slop\":{n},\"min_zero_rule\":{min},\"max_zero_rule\":{max}}}");
}
