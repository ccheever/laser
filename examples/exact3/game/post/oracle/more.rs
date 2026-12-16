use exact_game_post::*;
include!(concat!(env!("W"),"/canonical.rs"));

pub fn more(){
    let mut colors=vec![[0.18;3],[1.,0.4,0.03],[30.,12.,1.],[0.,0.,0.],[-1.,-10.,0.]];
    for i in 0..256 {
        let v=0.001*libm::powf(16000.,i as f32/255.);
        colors.push([v;3]);
    }
    let mut differing=0;
    let mut worst=0;
    for (i,rgb) in colors.into_iter().enumerate(){
        let a=AgX::default();
        for v in [a,AgX::punchy(),AgX{exposure:-0.85,contrast:0.,saturation:-1.}] {
            if i>5 && v!=a {continue}
            let expected=canonical(v,rgb);
            let actual=v.map_rgb(rgb);
            print!("agx");
            for x in [v.exposure,v.contrast,v.saturation].into_iter().chain(rgb).chain(expected){print!(" {}",x.to_bits());}
            println!();
            if actual!=expected{differing+=1;}
            for (x,y) in actual.into_iter().zip(expected){worst=worst.max(x.to_bits().abs_diff(y.to_bits()));}
        }
    }
    eprintln!("AgX platform map_rgb {differing} RGB differences, maximum {worst} ULP");
    steps::<AmbientOcclusion>(6);
    steps::<Bloom>(7);
    steps::<ContactShadows>(8);
    for (mode,look) in [LookPreset::daylight(-15.),LookPreset::golden_hour(-14.7),LookPreset::twilight(-12.6),LookPreset::night(-9.5)].into_iter().enumerate(){
        for (edit,v) in [look,look.without_ao(),look.without_bloom(),look.without_vignette(),look.contact_shadows(ContactShadows::sun([-0.4,-0.8,-0.4])),look.contact_shadows(Default::default()).without_contact_shadows()].into_iter().enumerate(){
            let a=v.ao.unwrap_or_default();
            let b=v.bloom.unwrap_or_default();
            let g=v.grade;
            let t=v.vignette;
            let flags=u32::from(v.ao.is_some())|u32::from(v.contact_shadows.is_some())<<1|u32::from(v.bloom.is_some())<<2;
            print!("preset {mode} {edit} {flags}");
            for x in [g.exposure,g.contrast,g.saturation,g.lift,g.gain,t.strength,t.radius,t.softness] {print!(" {}",x.to_bits());}
            print!(" {} {}",u32::from_le_bytes(t.colour),v.tone_map.curve as u32);
            for x in [a.intensity,a.radius,a.bias,b.threshold,b.intensity,b.radius] {print!(" {}",x.to_bits());}
            println!(" {}",a.samples);
        }
    }
}
fn steps<E:Effect>(id:u32){
    let textures=["post.scene","post.a","post.b","post.depth","bloom.1","bloom.2","bloom.3","bloom.4","bloom.5","bloom.6","ao.raw","ao.blur","cs.raw"];
    let fragments=["bloom_extract","bloom_reduce","bloom_expand","bloom_compose","ao_trace","ao_blur_h","ao_composite","cs_trace","cs_composite"];
    let texture=|s:&str|textures.iter().position(|&t|t==s).unwrap();
    for (index,s) in E::STEPS.unwrap().steps.iter().enumerate(){
        for (source,reads) in s.reads.iter().enumerate(){
            let (target,shift)=s.target.map(|(t,n)|(texture(t),n)).unwrap_or_default();
            let alpha=matches!(s.blend,exact_game_render_core::Blend::Alpha);
            print!("steps {id} {index} {source} {} {target} {shift} {} {} {}",s.level,s.filtered as u32,alpha as u32,reads.len());
            for i in 0..3 {print!(" {}",reads.get(i).map(|s|texture(s)).unwrap_or(0));}
            println!(" {}",fragments.iter().position(|&t|t==s.fragment).unwrap());
        }
    }
}
