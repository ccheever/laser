pub(super) fn checks() {
    use crate::report::Sample;
    use crate::row;
    for (n, w, h) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (1, 1, 1),
        (256, 1, 2),
        (257, 1, 1),
        (2, 3, 2),
    ] {
        let bytes =
            std::panic::catch_unwind(|| Layers::new(n, [w, h]).pixels.len()).unwrap_or_default();
        row("layerbytes", &[n, w, h, bytes as u32]);
    }
    for filter in [Filter::Nearest, Filter::Linear] {
        let mut arrays = Arrays::default();
        let mut l = Layers::new(2, [3, 2]);
        for (i, v) in l.pixels.iter_mut().enumerate() {
            *v = (i + of(filter)) as u8;
        }
        arrays.ask(filter, l);
        for (layer, rect) in [
            (0, [0, 0, 3, 2]),
            (1, [1, 1, 1, 1]),
            (2, [0, 0, 1, 1]),
            (0, [1, 2, 1, 1]),
            (0, [2, 1, 2, 1]),
            (1, [0, 0, 0, 1]),
            (1, [0, 0, 1, 0]),
            (0, [u32::MAX, 0, 1, 1]),
        ] {
            for flip in 0..4 {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    arrays
                        .place(
                            Region::Layer {
                                filter,
                                layer,
                                rect,
                            },
                            [flip & 1 != 0, flip & 2 != 0],
                            &mut Vec2::new(0., 0.),
                        )
                        .unwrap()
                }));
                let mut words = vec![layer, of(filter) as u32, flip, result.is_err() as u32];
                words.extend(rect);
                if let Ok((uv, at, kind)) = result {
                    words.extend(uv.map(f32::to_bits));
                    words.extend([
                        u32::from_le_bytes(at),
                        kind,
                        u32::from_le_bytes(arrays.sample(kind, at)),
                        u32::from_le_bytes(arrays.sample(1, at)),
                    ]);
                }
                row("layer", &words);
            }
        }
    }
}

// Use the original writer, including replacement order and decimal formatting.
// No upload is needed to specialize shaders, even for the largest images.
pub(super) fn layer_variants() {
    let marker = r#"@group(1) @binding(2) var sprite_sampler: sampler;
struct VertexOut
    @location(3) @interpolate(flat) meta_word: u32,
    out.meta_word = record.word1;
    out.position = depth_2d(out.position, record.word1);
    if (kind == 0u) {
textureSampleLevel(sprite_atlas, sprite_sampler, in.uv_or_local, 0.0)
        let s = textureSampleLevel(text_atlas, sprite_sampler, in.uv_or_local, 0.0) * in.colour;
if (kind <= 1u)
fn particle_vertex("#;
    let mut tested=0;
    for mask in 0..16u32 {
        for n in 0..=4usize {
            let mut arrays = Arrays::default();
            if mask&1 != 0 { arrays.ask(Filter::Nearest,Layers::new(1,[1,1])); }
            if mask&2 != 0 { arrays.ask(Filter::Linear,Layers::new(1,[1,1])); }
            if mask&4 != 0 { arrays.shelf=Some(Shelf::default()); }
            if mask&8 != 0 { arrays.atlas=Some(Kept::new(0,[1,1])); }
            let sizes=[[9,10],[99,100],[999,1000],[8192,1]];
            arrays.glyph_sets.borrow_mut().atlas=[475,7];
            for &size in &sizes[..n] {arrays.glyphs.push(Kept{handle:0,size,pixels:vec![]});}
            for hook in [false,true] {
                let f=if hook {Some(particle_layer_kinds as LayerKinds)} else {None};
                let text=arrays.patch_shader(marker.to_string(),f);
                let mut bytes=vec![0; text.len()];
                let dims=sizes[..n].as_flattened();
                let len=k::g2_layer_shader(marker.as_bytes(),hook,64|mask,475,7,dims,&mut bytes).unwrap() as usize;
                assert_eq!(len,text.len());
                assert_eq!(std::str::from_utf8(&bytes).unwrap(),text,"mask {mask} n {n}");
                assert_eq!(k::g2_layer_shader(marker.as_bytes(),hook,64|mask,475,7,dims,&mut []).unwrap() as usize,len);
                tested+=1;
                if hook && ((mask==15 || mask==4) || n==0 && mask<4) {
                    let hash=bytes.iter().fold(0u64,|h,&v|(h^v as u64).wrapping_mul(0x100000001b3));
                    crate::row("specialize",&[mask,n as u32,len as u32,hash as u32,(hash>>32) as u32]);
                }
            }
        }
    }
    std::fs::write("layer-count",tested.to_string()).unwrap();
}
