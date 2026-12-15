    for i in 0..8 {
        let count=layers.get(i).copied().unwrap_or_default();
        let enc=encodings.get(i).copied().unwrap_or(encodings[0]);
        let q=g3_native::g3_model_draw_pool(i as u32,count,enc as u32,anisotropy.into()).unwrap();
        if q.op==3 {
            let mode=[AddressMode::Repeat,AddressMode::ClampToEdge][q.target as usize];
            r.sampler_anisotropic(q.serial as u32,Filter::Linear,mode,Filter::Linear,q.generation as u8);
            continue;
        }
        pixels[i]=match q.op {
            1=>(0..q.count).map(|_|vec![0;q.offset as usize]).collect(),
            2=>vec![white_block(enc).to_vec()],
            _=>unreachable!()
        };
        let format=pool_format(enc,q.target&1==1);
        assert_eq!(format as u32,q.target);
        r.mip_array(q.serial as u32,POOLS[i],[q.first;2],q.count,format,q.generation);
    }
}
