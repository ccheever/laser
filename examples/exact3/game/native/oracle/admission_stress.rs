fn main(){
    let mut seed=0xc1e0a08du32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed};
    for case in 0..1_000_000 {
        let mut table=exact_game_render_core::ShaderKeys::default();
        for n in 0..case%4 {
            let name=["","a","a","日本語"][n].to_string();
            let words=vec![n as u32,next(),case as u32];
            table.0.insert(exact_game_render_core::Selection{name,words},
                exact_game_render_core::Row{key:exact_game_render_core::ShaderKey([case as u8;32]),text:case as u64});
        }
        let mut bytes=table.encode();
        let size=bytes.len();
        let trailer=vec![next() as u8;case%131];
        let mut digest=exact_gpu_manifest::sha256(&trailer).map(|b|format!("{b:02x}")).concat();
        bytes.extend_from_slice(&trailer);
        match (case/4)%10 {
            0=>bytes.truncate(next()as usize%size),
            1=>{let pos=next()as usize%size;bytes[pos]^=255;}
            2=>bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes()),
            3=>if size>=16 {bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());},
            4=>if size>16 {bytes[16]=255;},
            5=>digest.make_ascii_uppercase(),
            6=>digest.truncate(case%64),
            7=>bytes.push(0),
            _=>{}
        }
        let pin=(case%11!=0).then_some(digest.as_str());
        let expected=admit_bundle(&bytes,pin);
        let mut dst=[0;160];
        let n=native::gn_admit_bundle(&bytes,pin.unwrap_or("").as_bytes(),pin.is_some(),&mut dst).unwrap();
        let actual=if n==0 {Ok(())}else{Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap())};
        assert_eq!(actual,expected,"case {case}, {bytes:?} {pin:?}");
    }
    println!("1000000 shader bundles including key table and pin refusals");
}
