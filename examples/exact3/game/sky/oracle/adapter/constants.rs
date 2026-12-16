// Only Rust associated constants are produced here. Parameter values and
// decisions about individual scenes must call the K library at run time.
fn name(slot: u32) -> String {
    let mut dst = [0; 32];
    let n = k::sky_label(slot, &mut dst).unwrap();
    assert!((1..=32).contains(&n));
    std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()
}
fn main() {
    println!(
        "const VORTEX_STEPS: EffectSteps = EffectSteps {{ vertex: {:?}, single: {:?}, steps: &[",
        name(1),
        name(2)
    );
    for i in 0..2 {
        let mut a = [0; 5];
        assert!(k::sky_pass(i, &mut a).unwrap());
        let target = if a[1] == 0 {
            "None".to_string()
        } else {
            format!("Some(({:?},{}))", name(a[1].into()), a[2])
        };
        assert_eq!(a[4], 0);
        println!("EffectStep {{ fragment: {:?}, target: {target}, level: {}, filtered: {}, blend: Blend::Opaque, reads: [",name(i+3),a[0],a[3]!=0);
        for src in 0..3 {
            let labels: Vec<_> = (0..4)
                .map(|j| k::sky_read(i, src, j).unwrap())
                .take_while(|&v| v != 0)
                .map(name)
                .collect();
            println!("&{labels:?},");
        }
        println!("]}},");
    }
    println!("] }};\nimpl Effect for VolumetricVortex {{");
    println!("const NAME:&'static str={:?};", name(0));
    let mask = k::sky_effect().unwrap();
    for (i, flag) in ["DEPTH", "GLOBALS", "TIME", "SCENE_COVERAGE"]
        .iter()
        .enumerate()
    {
        println!("const {flag}:bool={};", mask & (1 << i) != 0);
    }
    println!("const STEPS:Option<&'static EffectSteps>=Some(&VORTEX_STEPS);");
    println!("const WGSL:&'static str=include_str!(\"vortex.wgsl\");");
    println!("const FIELDS:&'static [SnippetField]=&[");
    for i in 10..18 {
        println!(
            "SnippetField {{ name:{:?}, blend:ParameterKind::Blend }},",
            name(i)
        );
    }
    println!("];");
}
