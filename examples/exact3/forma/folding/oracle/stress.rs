fn main(){
    // Every alpha byte, every background channel, both branches of
    // the transfer curve, signed hex chunks and malformed near misses.
    let mut state=0x4c9c7106_u32;
    let mut difference=0;
    let mut max=0;
    let mut absolute=0.0f64;
    let mut accepted=0;
    let mut power=0;
    let mut delta=0;
    let mut largest=0.;
    let step=|s:&mut u32|{*s=s.wrapping_mul(1664525).wrapping_add(1013904223);*s};
    let n=1_000_000;
    for i in 0..n{
        let x=step(&mut state);
        let y=step(&mut state);
        let mut a=format!("#{x:08X}");
        let mut b=format!("#{:06x}",y>>8);
        match i%32{
            1=>a.replace_range(1..2,"+"),
            2=>a.replace_range(2..3,"+"),
            3=>a.replace_range(4..6,"é"),
            4=>a.truncate(7),
            5=>b.push_str("fe"),
            6=>b.push_str("ff"),
            7=>a.truncate(8),
            8=>a.replace_range(0..1," "),
            _=>{}
        }
        let oracle=portable_ratio(&a,&b);
        let got=exact_forma::ratio(&a,&b);
        assert_eq!(oracle.map(f64::to_bits),got.map(f64::to_bits),"{i} {a} {b}");
        accepted+=oracle.is_some() as usize;
        let platform=platform_ratio(&a,&b);
        if let (Some(u),Some(v))=(platform,oracle){
            difference+=(u!=v) as usize;max=max.max(u.to_bits().abs_diff(v.to_bits()));absolute=absolute.max((u-v).abs())
        }
        let z=(f64::from(x)/f64::from(u32::MAX)+0.055)/1.055;
        let p=z.powf(2.4);
        let q=libm::pow(z,2.4);
        power+=(p!=q) as usize;
        delta=delta.max(p.to_bits().abs_diff(q.to_bits()));
        largest=f64::max(largest,(p-q).abs());
    }
    println!(r#"{{"inputs":{n},"accepted":{accepted},"ratio_platform":{{"different":{difference},"max_ulp":{max},"max_abs":{absolute}}},"powf_platform":{{"different":{power},"max_ulp":{delta},"max_abs":{largest}}}}}"#)
}
