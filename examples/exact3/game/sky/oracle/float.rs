fn storm(a: &[f32; 37]) -> StormSky {
    StormSky {
        toward_sun: [a[0],a[1],a[2]], sun_illuminance:a[3],
        sun_colour:[a[4],a[5],a[6]], sun_disc:a[7],
        zenith:[a[8],a[9],a[10]], horizon:[a[12],a[13],a[14]],
        storm_colour:[a[16],a[17],a[18]], cloud_density:a[19],
        horizon_glow_colour:[a[20],a[21],a[22]], horizon_glow:a[23],
        origin_xz:[a[24],a[25]], storm_axis_xz:[a[26],a[27]],
        cloud_coverage:a[28], cloud_scale:a[29], cloud_speed:a[30],
        min_transmittance:a[31], storm_split:a[32], cloud_base_m:a[33],
        tick_hz:a[34], cloud_top_m:a[35], silver_lining:a[36],
    }
}
fn main() {
    let arm = cfg!(target_arch="aarch64");
    for a in [0f32,-0.] {
        for b in [0f32,-0.] {
            let (a,b)=(std::hint::black_box(a),std::hint::black_box(b));
            for (min,want) in [(true,a.min(b)),(false,a.max(b))] {
                assert_eq!(k::sky_extreme(a,b,arm,min).unwrap().to_bits(),want.to_bits());
            }
        }
    }
    let count=std::env::args().nth(1).map_or(100_000,|n|n.parse().unwrap());
    let mut seed=177u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let special=[-0.,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),
        0.00001,-0.00001,0.0001,-0.0001,1.,-1.,f32::MAX,f32::MIN];
    let old=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    for i in 0..count {
        let mut row=[1.;37];
        row[35]=450.;
        if i < 37*special.len() {row[i%37]=special[i/37];}
        else {
            for x in &mut row {*x=(next() as i32 as f32)*0.00001;}
            row[33]=row[33].abs()+1.;
            row[35]=row[33]+100.;
            for j in [19,29,34] {row[j]=row[j].abs()+0.001;}
            row[next() as usize%37]=f32::from_bits(next());
        }
        let sky=storm(&row);
        let mut buf=[173u8;256];
        let state=k::sky_change(k::SkyState::default(),false,true,false,arm,&row,&mut buf).unwrap();
        match std::panic::catch_unwind(||sky.validate()) {
            Ok(())=>{
                assert_eq!(state.error,0,"case {i}");
                let expected=sky.encode();
                assert_eq!(buf,expected,"payload {i} {row:?}");
                let animated=sky.cloud_speed.abs()>0.0001 && sky.cloud_density>0.0001;
                assert_eq!(state.flags,if animated {7} else {3});
            }
            Err(e)=>{
                assert_eq!(buf,[173u8;256]);
                assert_eq!((state.action,state.flags),(0,0));
                let mut msg=[0;96];
                let n=k::sky_error(state.error,&mut msg).unwrap();
                let actual=std::str::from_utf8(&msg[..n as usize]).unwrap();
                let want=e.downcast_ref::<&str>().copied().or_else(||e.downcast_ref::<String>().map(String::as_str)).unwrap();
                assert_eq!(actual,want,"case {i}");
            }
        }
    }
    std::panic::set_hook(old);
    let mut valid=[0.;32];
    assert!(k::sky_vortex_default(&mut valid).unwrap());
    for i in 0..count {
        let mut row=valid;
        if i<32*special.len() {row[i%32]=special[i/32];}
        else {row[next() as usize%32]=f32::from_bits(next());}
        let record=exact_game_sky::VolumetricVortex {
            origin_base_r:row[0..4].try_into().unwrap(),
            funnel_shape:row[4..8].try_into().unwrap(),
            sun_dir_density:row[8..12].try_into().unwrap(),
            sun_colour_silver:row[12..16].try_into().unwrap(),
            core_colour_dust_r:row[16..20].try_into().unwrap(),
            dust_colour_dust_h:row[20..24].try_into().unwrap(),
            wall_cloud:row[24..28].try_into().unwrap(),
            haze_colour_enable:row[28..32].try_into().unwrap()
        };
        let untouched=k::EffectRow{x:3.,y:4.,z:5.,w:6.};
        let mut rows=[untouched;8];
        let mut msg=[0;64];
        let n=k::effect_rows(&row,&mut rows,&mut msg).unwrap();
        match record.validate() {
            Err(expected)=>{
                assert_eq!(expected.as_bytes(),&msg[..n as usize]);
                assert_eq!(rows,[untouched;8]);
            }
            Ok(())=>{
                assert_eq!(n,0);
                for (chunk,r) in row.chunks_exact(4).zip(rows) {
                    for (v,w) in chunk.iter().zip([r.x,r.y,r.z,r.w]) {
                        assert_eq!(v.to_bits(),w.to_bits());
                    }
                }
            }
        }
    }
    println!("{}",count*2);
}
