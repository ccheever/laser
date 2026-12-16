use serde_json::{json,Value};
// @padding

fn check(padded:bool, bits:[u64;8],fixed:bool) {
    let [x,y,width,height,t,r,b,l]=bits.map(f64::from_bits);
    let [top,right,bottom,left]=if padded {[t,r,b,l]}else{[0.0;4]};
    // @original
    let expected=marker.map(f64::to_bits);
    let mut result=[u64::MAX;5];
    let capacity=if fixed {4} else {5};
    assert!(k::at_admission_marker(&bits,padded,cfg!(target_arch="aarch64"),&mut result[..capacity]).unwrap());
    assert_eq!(&result[..4],&expected,"padded={padded} frame={bits:x?}");
    assert_eq!(result[4],u64::MAX);
    if fixed {
        if bits.map(f64::from_bits).iter().all(|x| x.is_finite()) && marker.iter().all(|x|x.is_finite()){
            let window=json!([x,y,width,height]);
            let row=json!({"safeArea":[t,r,b,l],"padding":[top,right,bottom,left],
                           "marker":marker,"window":window,"scroll":window});
            check_padding(&row,padded).unwrap();
        }
        println!("{}",json!([padded,bits,expected]));
    }
}
fn main(){
    let base=[2.0f64,4.0,393.0,852.0,62.0,19.0,34.0,23.0].map(f64::to_bits);
    for padded in [false,true] {
        for i in 0..8 {
            for val in [0.0,-0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),
                        f64::from_bits(0x7ff2cecbcba31b0e),f64::from_bits(0xfff80000000000d1),-13.5,0.1,1.0e19] {
                let mut f=base;
                f[i]=val.to_bits();
                check(padded,f,true);
            }
        }
    }
    check(true,[0x8e5301701ff8557d,0xbac2dbf4a6388b48,0x289b27e0ad58b4f7,0x488969c21988d9ba,
                0xed9f684449bb0d01,0x96fe5efb9651497c,0x8f79b7374c51f01b,0x7ff2cecbcba31b0e],true);
    let special=[0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000000,0x7ff0000000000002,
                 0xfff0000000000001,0xfff8000000000000,0,1<<63];
    for a in special {
        for b in special {
            check(true,[a,a,a,a,b,0,0,b],false);
        }
    }
    let mut seed=1812u64;
    let mut compared=0;
    for _ in 0..limit(){
        let f=std::array::from_fn(|_|next(&mut seed));
        check(next(&mut seed)&64!=0,f,false);
        compared+=1;
    }
    println!("compared {compared}");
}
