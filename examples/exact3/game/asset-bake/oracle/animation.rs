use crate::{gltf_animation::{read,Budget},gltf_json,hex,simulation::clip_loan};
use exact_game_asset::{model::NONE,animation::RigNode};
use exact_game_core::math::Pose;

pub fn harvest(){
    let template=r#"{"bufferViews":[{"buffer":0,"byteLength":8},{"buffer":0,"byteLength":24,"byteOffset":8}],"accessors":[{"bufferView":0,"componentType":5126,"type":"SCALAR","count":2},{"bufferView":1,"componentType":5126,"type":"VEC3","count":2}],"animations":[{"name":"play","samplers":[{"input":0,"output":1}],"channels":[{"sampler":0,"target":{"node":0,"path":"translation"}}],"extras":{"exact":{"markers":[{"time":0.5,"name":"b"},{"time":0.25,"name":"a"},{"time":0.5,"name":"c"}]}}}]}"#;
    let bin=[0f32,0.5,0.,0.,0.,3.,4.,5.].into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>();
    let nodes=[RigNode{parent:NONE,source:0,name:"",rest:Pose::IDENTITY}];
    for (old,new) in [
        ("",""),("translation","scale"),("translation","rotation"),("translation","weights"),
        ("translation","offset"),("play",""),(r#""node":0"#,r#""node":2"#),
        (r#""node":0"#,r#""node":"unknown""#),("0.25","2.0"),("0.25","-1.0"),
        (r#""name":"b""#,r#""name":"""#),(r#""markers""#,r#""rootMotion":0,"markers""#),
        (r#""markers""#,r#""rootMotion":1,"markers""#),
        (r#""input":0"#,r#""interpolation":"STEP","input":0"#),
        (r#""input":0"#,r#""interpolation":"BOGUS","input":0"#),
        (r#""input":0"#,r#""interpolation":"CUBICSPLINE","input":0"#),
        (r#""channels":["#,r#""channels":[{"sampler":0,"target":{"node":0,"path":"translation"}},"#),
        (r#""output":1"#,r#""output":0"#),(r#""output":1"#,r#""output":5"#),
        (r#""output":1"#,r#""output":1},{"input":0,"output":0"#),
        (r#""output":1"#,r#""output":1},{"input":1,"output":1"#),
    ]{
        let src=template.replace(old,new);
        let json=gltf_json::parse(src.as_bytes()).unwrap();
        let mut words=Vec::new();
        let wire;
        let code=match read(&json,&bin,&nodes,12,0,&mut Budget::new(0)){
            Ok(mut list)=>{
                let animation=list.pop().unwrap();
                assert_eq!(animation.name,"play");
                let clip=animation.simulation;
                wire=exact_game_core::data::encode(&clip);
                words.push(animation.length);
                for c in &animation.curves{words.push(c.len()as u32);}
                words.push(clip.root().map_or(0,|c|c.keys.len()as u32));
                words.push(clip.markers().len()as u32);
                for c in animation.curves{
                    for k in c{
                        words.extend([k.tick,k.interpolation]);
                        for v in [k.value,k.out,k.into]{words.extend(v.map(f32::to_bits));}
                    }
                }
                if clip.root().is_some(){
                    let (_,raw)=clip_loan(std::slice::from_ref(&clip));
                    words.extend(&raw[8..8+14*words[4]as usize]);
                }
                for m in clip.markers(){words.extend([m.tick,m.name.as_bytes()[0]as u32]);}
                0
            }
            Err(e)=>{
                wire=e.message.as_bytes().to_vec();
                match e.id{
                "A-model-clip-name"=>2,"A-model-morph"=>10,"A-model-channel"=>12,
                "A-model-root"=>18,"A-model-sampler"=>13,
                "A-model-target" if e.message.contains("outside")=>8,
                "A-model-target" if e.message.contains("bounded")=>7,
                "A-model-target"=>11,
                "A-model-marker" if e.message.contains("outside")=>22,
                "A-model-marker"=>23,
                "A-model-keys" if e.message.contains("times must be")=>5,
                "A-model-keys" if e.message.contains("sampler output must")=>6,
                "A-model-keys" if e.message.contains("output kind")=>14,
                "A-model-keys" if e.message.contains("index past")=>4,
                _=>panic!("{} {}",e.id,e.message),
            }}
        };
        println!("animation {code} {} {} {} {}",hex(src.as_bytes()),hex(&bin),
            hex(&words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),hex(&wire));
    }
}
