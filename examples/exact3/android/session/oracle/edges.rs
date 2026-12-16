include!(env!("ANDROID_BINDINGS"));
include!("zeros.rs");
include!(env!("ANDROID_STOCK_EDGES"));

fn main(){
    let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let (min,max)=zero_rules();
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
        assert_eq!(result,[m.width,m.height,m.baseline].map(f32::to_bits),"measure {i} {text:?} {four:?}");
        let stock=viewport(size,width,density,scale);
        let ok=ffi::and_viewport(size,width,density,scale,&mut result).unwrap();
        assert_eq!(stock.ok(),ok.then_some(result),"viewport {i} {four:?}");
        let (t,now)=if i<100{(d[i%10],d[i/10])}else{(f64::from_bits(next()),f64::from_bits(next()))};
        assert_eq!(ffi::and_observe(t,now,max).unwrap().to_bits(),observe(t,now).to_bits(),"observe {i} {t:?} {now:?}");
        assert_eq!(ffi::and_slop(t).unwrap().to_bits(),slop(t).to_bits(),"slop {i} {t:?}");
        n+=1;
    }
    println!("{{\"measure\":{n},\"viewport\":{n},\"observe\":{n},\"slop\":{n},\"min_zero_rule\":{min},\"max_zero_rule\":{max}}}");
}
