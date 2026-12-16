pub fn sample_vectors() {
    let unit = include_str!(concat!(env!("RUST_TREE"), "/gpu/bake/src/tests.rs"));
    let wgsl = unit
        .split_once("fn compute_reflection_storage_textures_and_filterability_walk")
        .unwrap()
        .1
        .split_once("let wgsl = \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let calls = "@group(0) @binding(0) var a: texture_2d<f32>;
    @group(0) @binding(1) var b: texture_2d<f32>;
    @group(0) @binding(2) var c: texture_2d<f32>;
    @group(0) @binding(3) var s: sampler;
    fn sample(t:texture_2d<f32>)->vec4f {return textureSampleLevel(t,s,vec2f(),0.);}
    fn unused()->vec4f {return sample(c);}
    @fragment fn f()->@location(0) vec4f {
        var x=vec4f();
        if true {x=sample(a);} else {x=sample(b);}
        loop {x+=sample(a);break;}
        return x;
    }
    @fragment fn g()->@location(0) vec4f {return unused();}";
    for text in [wgsl, calls, "@compute @workgroup_size(1) fn empty() {}"] {
        let module = naga::front::wgsl::parse_str(text).unwrap();
        for ep in &module.entry_points {
            let (offsets, words) = graph(&module, &ep.function);
            let filtered = filtered_texture_globals(&module, &ep.function);
            let bytes = module
                .global_variables
                .iter()
                .map(|(h, _)| filtered.contains(&h) as u8)
                .collect::<Vec<_>>();
            println!(
                "filter {} {} {}",
                crate::list(&offsets),
                crate::list(&words),
                crate::hex(&bytes)
            );
        }
    }
}
