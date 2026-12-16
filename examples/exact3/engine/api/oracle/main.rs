mod replies;
mod viewport;
use exact_engine_api::*;
mod k {
    include!(env!("BINDINGS"));
}

fn random(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}

fn main() {
    if std::env::args().nth(1).as_deref()==Some("bench") {return bench()}
    if replies::child() {return}
    replies::check();
    let mut seed = 0x7ec3;
    let edges = [0, 1, 1 << 63, u64::MAX, f64::MAX.to_bits(), f64::INFINITY.to_bits(),
                 f64::NEG_INFINITY.to_bits(), f64::NAN.to_bits(), (-1f64).to_bits()];
    let mut tested=0;
    for bits in edges.into_iter().chain((0..10000).map(|_| random(&mut seed))) {
        let expected = Arrival::try_from(f64::from_bits(bits)).map_or(0, |a| !a.ms().to_bits());
        assert_eq!(k::ea_checked_reading(bits).unwrap(), expected, "{bits:x}");
        tested+=1;
    }
    println!("{tested} arrivals matched");
    let mut states=0;
    for i in 0..1_000_000 {
        let a=if i<edges.len()*edges.len(){edges[i%edges.len()]}else{random(&mut seed)};
        let b=if i<edges.len()*edges.len(){edges[i/edges.len()]}else{random(&mut seed)};
        let token=|ingress| k::EaClockFields{mask:4,ingress,observed:0};
        let x=k::ea_clock_field(&Default::default(),0,&token(a)).unwrap();
        let y=k::ea_clock_field(&x,1,&token(b)).unwrap();
        let ingress=Arrival::try_from(f64::from_bits(a));
        let pair=ingress.and_then(|v|v.with_observation(f64::from_bits(b)));
        for (mask,state,stock) in [(4,token(a),ingress),(3,y,pair)] {
            let got=k::ea_clock_finish(&state).unwrap();
            if let Ok(v)=stock {
                assert_eq!((got.mask,got.ingress),(mask,!v.ms().to_bits()));
                let out=k::ea_clock_emit(got.ingress,got.observed).unwrap();
                assert_eq!((out.mask,out.ingress),(mask,v.ms().to_bits()));
                if let Some(ms)=v.observed_ms(){
                    assert_eq!((got.observed,out.observed),(ms.to_bits(),ms.to_bits()));
                }else{assert!(f64::from_bits(got.observed).is_nan())}
            }else{assert_eq!(got.mask,1)}
            states+=1;
        }
    }
    println!("{states} clock forms matched");
    viewport::check(&mut seed);
}

fn bench() {
    use std::hint::black_box;
    use std::time::Instant;
    let mut seed=0x7ec3;
    let input:[u64;4096]=std::array::from_fn(|_|random(&mut seed));
    let rust=|bits| Arrival::try_from(f64::from_bits(bits)).map_or(0, |a| !a.ms().to_bits());
    let laser=|bits| k::ea_checked_reading(bits).unwrap();
    for &v in &input {assert_eq!(rust(v),laser(v))}
    fn time(input:&[u64], f:impl Fn(u64)->u64) -> (u128,u64) {
        let mut sum=0u64;
        let start=Instant::now();
        for _ in 0..256 {
            for &x in input {sum=sum.wrapping_add(black_box(f(black_box(x))))}
        }
        (start.elapsed().as_nanos(),sum)
    }
    assert_eq!(time(&input,rust).1,time(&input,laser).1);
    println!("arrival_ingress samples_ns elements=1048576 input_bytes={} result_bytes=8 heap_bytes_in_loop=0",std::mem::size_of_val(&input));
    for i in 0..3 {
        let (a,b);
        if i%2==0 {a=time(&input,rust);b=time(&input,laser)}
        else {b=time(&input,laser);a=time(&input,rust)}
        let noise=time(&input,rust);
        assert_eq!(a.1,b.1);
        assert_eq!(a.1,noise.1);
        println!("pair={i} rust={} k={} rust_repeat={} sum={}",a.0,b.0,noise.0,a.1);
    }
}
