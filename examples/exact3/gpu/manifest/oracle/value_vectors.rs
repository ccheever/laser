// Native arena offsets may point anywhere. Model K's deterministic
// allocation sequence independently for exact reverse-direction vectors.
fn returned<T: Value>(id: u32, v: &T, build: impl FnOnce(&mut Vec<u8>, usize)) {
    let mut out = vec![0; 8];
    set(&mut out, 0, 8);
    let n = if id == 11 { 8 } else { 5 };
    reserve(&mut out, n);
    build(&mut out, 8);
    let canonical = arena(&T::get_value(&out, 8));
    assert_eq!(canonical, arena(v));
    let raw = match id {
        11 => wire::pack(&BakedMetalVariant::get_value(&out, 8)),
        12 => wire::pack(&BakedVulkanShader::get_value(&out, 8)),
        13 => wire::pack(&BakedDxilShader::get_value(&out, 8)),
        _ => unreachable!(),
    };
    store(31, id, &canonical, "layout", 0, raw.clone());
    store(32, id, &raw, "parse", 0, out);
}

fn both<T: Value + wire::Field>(v: &T) {
    let a = arena(v);
    let raw = wire::pack(v);
    store(31, T::ID, &a, "layout", 0, raw.clone());
    store(32, T::ID, &raw, "parse", 0, a);
}

pub fn examples(metal: &[BakedMetalVariant], vk: &BakedVulkanShader, dx: &BakedDxilShader) {
    macro_rules! put {
        ($a:ident,$base:ident,$v:ident,$($i:literal:$f:ident),+) => {
            $(let x=$v.$f.put_value($a);set($a,$base+8*$i,x);)+
        }
    }
    for m in metal {
        returned(11, m, |a, b| {
            put!(a,b,m,6:manifest_sha256,0:key,1:vertex_layouts_hash,2:vertex_layouts,3:abi,4:reflection,5:stages,7:libraries);
        });
    }
    returned(12, vk, |a, b| {
        put!(a,b,vk,2:manifest_sha256,0:reflection,1:vertex_layouts,4:interfaces,3:modules);
    });
    returned(13, dx, |a, b| {
        put!(a,b,dx,2:manifest_sha256,0:reflection,1:vertex_layouts,4:interfaces,3:containers);
    });
    store(
        33,
        75,
        &arena(&metal.to_vec()),
        "trace",
        0,
        wire::trace(metal),
    );
    store(
        31,
        75,
        &arena(&metal.to_vec()),
        "metal-list",
        0,
        wire::pack(&metal.to_vec()),
    );
    store(
        31,
        76,
        &arena(&vec![vk.clone()]),
        "vulkan-list",
        0,
        wire::pack(&vec![vk.clone()]),
    );
    store(
        31,
        77,
        &arena(&vec![dx.clone()]),
        "dxil-list",
        0,
        wire::pack(&vec![dx.clone()]),
    );
    both(&vk.reflection.entries[0]);
    both(&metal[1].vertex_layouts);
    both(&vec![u64::MAX, 42]);
    both(&vec![Some(0u8), None, Some(255)]);
    both(&Some(vk.interfaces[0].clone()));
    both(&None::<StageInterface>);
    both(&[u32::MAX, 1, 2]);
    let mut stage = metal[0].stages[0].clone();
    stage.bindings[0].binding_array_size = Some(u32::MAX);
    stage.bindings[0].texture = Some(255);
    stage.bindings[0].sampler = Some(0);
    stage.vertex_buffer_slots = vec![1, 2, 255];
    both(&stage);
}
