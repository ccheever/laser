impl DiffuseBounce {
    fn encode(&self)->[u8;128] {
        let mut raw=[0;32];
        for (p,row) in self.patches.iter().zip(raw.chunks_exact_mut(8)){
            let c=p.centre;
            let [x,z]=p.half_size;
            let [r,g,b]=p.radiance;
            row.copy_from_slice(&[c.x,c.y,c.z,x,z,r,g,b].map(f32::to_bits));
        }
        let mut bytes=[0;128];
        match k::g3_bounce_encode(k::G3DiffuseBounce{patch_first:0},&raw,&mut bytes).unwrap(){
            0=>bytes,1=>panic!("negative bounce size or radiance"),2=>panic!("non-finite bounce patch"),_=>unreachable!()
        }
    }
}
