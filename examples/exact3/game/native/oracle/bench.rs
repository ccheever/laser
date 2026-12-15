fn main() {
    use std::hint::black_box;
    use std::time::Instant;
    let rgba=random(256*128*4);
    let measure=|k: bool| {
        let mut output=[0u32;8];
        let start=Instant::now();
        for _ in 0..100 {
            let input=black_box(&rgba);
            if k {
                assert_eq!(native::gn_metrics(input,256,128,&mut output).unwrap(),0);
            } else {
                output=words(frame_metrics(input,256,128));
            }
            black_box(output);
        }
        (start.elapsed().as_nanos(),output)
    };
    println!("round,rust_ns,k_ns,rust_control_ns");
    for i in 0..11 {
        let first=measure(i%2==1);
        let second=measure(i%2==0);
        let (r,k)=if i%2==1 {(second,first)} else {(first,second)};
        let control=measure(false);
        assert_eq!(r.1,k.1);
        assert_eq!(r.1,control.1);
        println!("{i},{},{},{}",r.0,k.0,control.0);
    }
}
