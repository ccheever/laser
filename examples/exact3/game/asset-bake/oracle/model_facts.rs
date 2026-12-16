use crate::{hex,models};
use exact_game_asset_bake::{facts::{baked_model_facts, FitContract,normalize_static_record},gltf::{bake,BakedModel}};

fn report(input:Vec<u8>){
    let baked=BakedModel{record:input,pictures:vec![],clips:vec![]};
    let b=&baked.record;
    let mut words=Vec::new();
    let mut mask=0u32;
    match baked_model_facts(&baked){
        Ok(f)=>{
            words.extend([0,u32::from(f.animated),f.bytes as u32,f.vertices,f.triangles,f.parts,f.materials,f.nodes,f.pictures,f.clips as u32]);
            for v in [f.bounds_min,f.bounds_max,f.extents,f.foot_pivot_offset]{
                words.extend(v.unwrap_or_default().map(f32::to_bits));
            }
            let fit=FitContract{max_triangles:Some(0),min_height_m:Some(100.),max_height_m:Some(-1.),
                max_extent_m:Some(0.),max_foot_pivot_offset_m:Some(0.)};
            for err in fit.check("triangle",&f).unwrap_err(){
                let s=&err.message;
                let bit=if s.contains("triangles"){1}else if s.contains("below"){2}else if s.contains("height"){4}
                    else if s.contains("extent"){8}else if s.contains("offset"){16}else{panic!("{err:?}")};
                assert!(bit>mask);
                mask|=bit;
                let ext=f.extents.unwrap_or_default();
                let off=f.foot_pivot_offset.unwrap_or_default();
                let values=[f.triangles,ext[0].to_bits(),ext[1].to_bits(),ext[2].to_bits(),
                    off[0].to_bits(),off[1].to_bits(),off[2].to_bits()];
                println!("fittext {} {} {} {}",bit.trailing_zeros(),
                    hex(&values.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()),
                    hex(err.message.as_bytes()),hex(err.fix.as_bytes()));
            }
        }
        Err(e)=>{let code=if e.message.starts_with("bytes are"){1}else if e.message.ends_with("Field"){824}
            else if e.message.ends_with("Bound"){838}else if e.message.ends_with("Version"){823}
            else if e.message.ends_with("Length"){827}else{panic!("{e:?}")};
            words.push(code);
            println!("facterror {code} 0 {} {} {}",hex(&b[..b.len().min(6)]),hex(e.message.as_bytes()),hex(e.fix.as_bytes()));
        },
    }
    let packed=words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
    println!("modelstats {mask} {} {}",hex(b),hex(&packed));
}

fn scale(b:&[u8],scale:f32){
    let (code,data)=match normalize_static_record(b,scale){
        Ok(v)=>(0,v),
        Err(e)=>{
            let code=if e.message.contains("scale"){2}else if e.message.starts_with("bytes"){1}
            else if e.message.contains("skinned"){3}else if e.message.contains("normalized model"){1824}
            else if e.message.ends_with("Field"){824}else{panic!("{e:?}")};
            println!("facterror {code} {} {} {} {}",scale.to_bits(),hex(&b[..b.len().min(6)]),hex(e.message.as_bytes()),hex(e.fix.as_bytes()));
            (code,Vec::new())
        }
    };
    println!("normalize {} {code} {} {}",scale.to_bits(),hex(b),hex(&data));
}

pub fn harvest(){
    for v in [f32::MAX,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,-0.,0.03125,0.09375,0.12345,
        f32::from_bits(1),-0.99999,1e-5,1e15,-43.12345,8388607.5,8388608.,1.5] {
        println!("places4 {} {}",v.to_bits(),hex(format!("{v:.4}").as_bytes()));
    }
    let two=models::changed_json(r#""nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}"#,
        r#""nodes":[{"mesh":0},{"mesh":0,"translation":[3,4,5]}],"scenes":[{"nodes":[0,1]}"#);
    let pair=bake(&two,"test.glb").unwrap();
    assert_eq!(baked_model_facts(&pair).unwrap().triangles,2);
    report(pair.record);
    for node in ["",",\"translation\":[-3,2,5]",",\"scale\":[3,0.75,4]"]{
        let b=bake(&models::triangle("",node),"test.glb").unwrap().record;
        report(b.clone());
        for x in [1.,0.1,2.5,0.,-2.,f32::NAN,f32::INFINITY]{scale(&b,x);}
        let mut bad=b.clone();
        bad[6]=1;
        scale(&bad,1.);
        report(bad);
        for i in [0usize,4,5] {
            let mut v=b.clone();
            v[i]=255;
            report(v.clone());
            scale(&v,1.);
        }
        report(b[..b.len()-1].to_vec());
    }
    let input=include_str!("indexed.hex").split_whitespace().collect::<String>();
    let anim=(0..input.len()).step_by(2).map(|i|u8::from_str_radix(&input[i..i+2],16).unwrap()).collect::<Vec<_>>();
    scale(&anim,1.);
    report(anim);
    for value in [-0.,-1e-12,-f32::MAX,-f32::from_bits(1),-0.2,f32::NEG_INFINITY]{scale(&[],value);}
    report(vec![]);
    scale(&[],1.);
}
