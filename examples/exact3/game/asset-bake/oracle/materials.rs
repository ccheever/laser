use crate::{hex,models,gltf_json::{self,Json,Result}};
use exact_game_asset::model::{Material,NONE};

fn capture(src:&str){
    let json=gltf_json::parse(src.as_bytes()).unwrap();
    let mut words=vec![];
    let mut text=vec![];
    let mut code=0;
    match materials(&json,"art/characters/a.glb"){
        Ok((materials,pictures))=>{
            words.extend([materials.len()as u32,pictures.len()as u32]);
            for m in materials{
                words.extend(m.base.map(f32::to_bits));
                words.extend(m.emissive.map(f32::to_bits));
                words.extend([m.metallic.to_bits(),m.roughness.to_bits(),m.cutoff.to_bits(),m.flags,m.normal_scale.to_bits(),m.occlusion_strength.to_bits()]);
                for slot in m.pictures{words.extend(slot);}
            }
            for p in pictures{
                words.extend([text.len()as u32,(text.len()+p.path.len())as u32,p.srgb as u32]);
                text.extend(p.path.as_bytes());
            }
        }
        Err(e)=>code=MODEL_ERRORS.iter().position(|&s|s==e).unwrap_or_else(||panic!("{e}")),
    }
    let data=words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
    println!("material {code} {} {} {}",hex(src.as_bytes()),hex(&data),hex(&text));
}

pub fn harvest(){
    for uri in ["../art.png","%2e%2e/a%20b.PNG","a/%2F/./x.png","a.jpg","a%","a%f","%xz","%ff","%+1.png",
        "/file.png","../../../x.png","a%00.png","%3f.png","x#abc.png","file:ab.png","a%5Cb.png","λ.png"]{
        capture(&models::split(&models::textured(uri,true)).0);
    }
    for src in [r#"{"meshes":[{"primitives":[{}]}]}"#,r#"{"meshes":[]}"#,r#"{}"#,
        r#"{"meshes":[],"materials":[{"alphaMode":"BLEND","doubleSided":true,"emissiveFactor":[1,2,3],"pbrMetallicRoughness":{"roughnessFactor":0.75,"baseColorFactor":[0.2,0.4,0.8,1]}}]}"#,
        r#"{"meshes":[],"materials":[{"alphaMode":"weird"}]}"#, r#"{"meshes":[],"materials":[{"alphaMode":2}]}"#,
        r#"{"meshes":[],"materials":[{"doubleSided":4}]}"#,r#"{"meshes":[],"materials":[{"emissiveFactor":[1]}]}"#,
        r#"{"meshes":[],"materials":[{"alphaCutoff":"x"}]}"#,r#"{"meshes":[],"materials":[{"normalTexture":{}}]}"#,
        r#"{"meshes":[],"materials":[{"normalTexture":{"index":0,"texCoord":1}}]}"#]{capture(src);}
    let rich=r#"{"meshes":[{"primitives":[{}]}],"images":[{"uri":"x.png"}],"textures":[{"source":0,"sampler":0}],"samplers":[{"magFilter":9729,"minFilter":9987,"wrapS":33071,"wrapT":33648}],"materials":[{"normalTexture":{"scale":2,"index":0},"occlusionTexture":{"index":0,"strength":0.25},"alphaMode":"MASK","emissiveTexture":{"index":0}}]}"#;
    for (from,to) in [("none",""),("9729","9728"),("9987","9986"),("33071","1"),("33648","null"),("33071","-1"),("\"sampler\":0","\"sampler\":1"),("\"source\":0","\"source\":1")]{
        capture(&rich.replace(from,to));
    }
}

pub fn trees(){
    tree(r#"{"nodes":[{}],"scenes":[{"nodes":[-1]}]}"#,false);
    tree(r#"{"nodes":[{}],"scenes":[{"nodes":[1.5]}]}"#,true);
    for node in ["{}",r#"{"name":"a","translation":[-3,2,0],"children":[2,1]}"#,
        r#"{"mesh":7,"rotation":[0,1,0,0],"scale":[-1,0.5,1]}"#,r#"{"rotation":[1,2,3,4]}"#,
        r#"{"rotation":[0,0,0,0.99]}"#,r#"{"children":[0]}"#,r#"{"children":[4]}"#,
        r#"{"children":[1,1]}"#,r#"{"children":[0,1,2,0]}"#,r#"{"children":[1.5]}"#,r#"{"name":0}"#,
        r#"{"mesh":-1}"#,r#"{"scale":[1]}"#,r#"{"skin":1}"#,r#"{"weights":[]}"#,
        r#"{"translation":"x"}"#,r#"{"translation":[null,0,0]}"#,r#"{"translation":[-0.0,0.5,9],"children":[1]}"#,
        r#"{"matrix":[],"scale":[1,2,3]}"#,r#"{"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,1,2,3,0]}"#,
        r#"{"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,1,2,3,1]}"#]{
        let src=format!(r#"{{"scenes":[{{"nodes":[0]}}],"nodes":[{node},{{"name":"child","scale":[1,-1,2],"rotation":[0,0,1,0]}},{{"translation":[1.5,2,3]}}]}}"#);
        tree(&src,false);
        if node.contains("skin"){tree(&src,true);}
    }
    for s in [r#"{"scenes":[{"nodes":[]}],"nodes":[]}"#,r#"{"scenes":[{"nodes":[0]}],"nodes":[]}"#,
        r#"{"scene":1,"nodes":[],"scenes":[]}"#,r#"{"nodes":[]}"#,r#"{"scene":-1,"nodes":[]}"#]{tree(s,false);}
}

fn tree(src:&str,animated:bool){
    let root=gltf_json::parse(src.as_bytes()).unwrap();
    let mut words=vec![];
    let mut code=0;
    match nodes(&root,animated){
        Ok((nodes,worlds,sources))=>{
            for ((n,w),i) in nodes.into_iter().zip(worlds).zip(sources){
                words.extend([i as u32,n.parent,n.mesh,n.name as u32,(n.name>>32)as u32]);
                words.extend(n.matrix.map(f32::to_bits));
                words.extend(w.map(f32::to_bits));
            }
        }
        Err(e)=>code=MODEL_ERRORS.iter().position(|&s|s==e).unwrap_or_else(||panic!("{e}")),
    }
    println!("tree {animated} {code} {} {}",hex(src.as_bytes()),hex(&words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()));
}

pub fn geometry(){
    let mut cases=vec![
        models::triangle("",""),models::float_colours(),
        models::triangle("",r#","translation":[1,-2,3],"scale":[-1,2,3]"#),
        models::triangle("",r#","rotation":[0,0,1,0]"#),
        models::textured("paint.png",true),models::textured("paint.png",false),
        models::changed_json("2.0","1.0"),
        models::changed_json(r#""indices":3"#,r#""mode":1,"indices":3"#),
        models::changed_json(r#""NORMAL":1"#,r#""NORMAL":2"#),
        models::changed_json(r#""COLOR_0":2"#,r#""COLOR_0":3"#),
        models::changed_json(r#""mesh":0"#,r#""mesh":2"#),
        models::changed_json(r#""mesh":0"#,r#""name":"empty""#),
        models::changed_json(r#""indices":3"#,r#""indices":0"#),
        models::changed_json(r#","COLOR_0":2"#,""),
        models::changed_json(r#""mesh":0"#,r#""mesh":0},{"mesh":0,"translation":[3,4,5]"#),
    ];
    cases.extend(models::hostile().into_iter().filter(|(n,_)| *n!="joint past unsupported skeleton").map(|(_,b)|b));
    let (json,mut bin)=models::split(&models::triangle("",""));
    bin[36..48].fill(0);
    cases.push(models::glb(&json,bin.clone()));
    bin[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
    cases.push(models::glb(&json,bin));
    for src in cases {
        let (code,record)=match exact_game_asset_bake::gltf::bake(&src,"triangle.glb"){
            Ok(m)=>(0,m.record),
            Err(e)=>{
                assert_eq!(e.id,"A-model");
                let code=MODEL_ERRORS.iter().position(|m|*m==e.message)
                    .or_else(||crate::document::MESSAGES.iter().position(|m|*m==e.message).map(|i|100+i))
                    .unwrap_or_else(||panic!("{}",e.message));
                (code,vec![])
            }
        };
        println!("geometry {code} {} {}",hex(&src),hex(&record));
    }
}
