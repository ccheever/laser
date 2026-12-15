use crate::{Fault,gltf_json::{self,Json},gltf_motion::no,gltf::model_fault,gltf_accessor::Accessor,hex};
type Result<T>=std::result::Result<T,Fault>;

fn motion(src:&str){
    let json=gltf_json::parse(src.as_bytes()).unwrap();
    let (code,place)=match preflight(&json){
        Ok(())=>(0,""),
        Err(ref e)=>{
            let code=match e.id{
                "A-model"=>1,
                "A-model-influences"=>4,
                "A-model-morph" if e.message.starts_with("nodes")=>5,
                "A-model-morph" if e.message.contains("primitives")=>3,
                "A-model-morph"=>2,
                _=>panic!("{} {}",e.id,e.message),
            };
            let place=if code==1{String::new()}else{e.message.split_once(':').unwrap().0.to_string()};
            println!("motion {code} {} {}",hex(src.as_bytes()),hex(place.as_bytes()));
            return;
        }
    };
    println!("motion {code} {} {}",hex(src.as_bytes()),hex(place.as_bytes()));
}

pub fn harvest(){
    for src in [r#"{"meshes":[],"nodes":[]}"#,r#"{}"#,r#"{"meshes":[{}]}"#,r#"{"meshes":[]}"#,
        r#"{"meshes":[{"primitives":[]},{"weights":[]}]}"#,
        r#"{"meshes":[{"primitives":[]},{"primitives":[{},{"targets":[]}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"JOINTS_0":0,"WEIGHTS_0":1}}]}],"nodes":[{},{}]}"#,
        r#"{"meshes":[{"primitives":[{},{"attributes":{"JOINTS_1":0}}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"WEIGHTS_":0}}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"WEIGHTS_00":0}}]}]}"#,
        r#"{"meshes":[],"nodes":[{},{},{"weights":[1]}]}"#]{motion(src);}
    for (values,hz,cubic) in [
        (vec![0.,0.1,0.25],60,false),(vec![0.,1.0625],8,false),(vec![0.,1.01],60,true),
        (vec![0.],60,false),(vec![0.],60,true),(vec![0.,1.],0,false),
        (vec![0.,65535.],1,true),(vec![0.,65536.],1,true),(vec![-1.,0.],60,false),
        (vec![0.,0.001],60,false),(vec![1.,0.5],60,true),(vec![0.,f32::NAN],60,true),
        (vec![f32::INFINITY],60,false),(vec![0.001],1,false),(vec![0.,1.,1.],16,false)
    ]{
        let input=values.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
        let interpolation=if cubic{"CUBICSPLINE"}else{"LINEAR"};
        let template=format!(r#"{{"accessors":[{{"componentType":5126,"count":{},"type":"SCALAR","bufferView":0}}],"bufferViews":[{{"buffer":0,"byteLength":{}}}],"sampler":{{"input":0,"interpolation":"{interpolation}"}}}}"#,values.len(),input.len());
        let root=gltf_json::parse(template.as_bytes()).unwrap();
        let mut expected=vec![];
        let (code,index)=match times(&root,&input,root.get("sampler"),hz,"sampler"){
            Ok((ticks,len))=>{expected.push(len);expected.extend(ticks);(0,0)},
            Err(e)=>{
                let code=match e.id{
                    "A-model-key-order"=>5,
                    "A-model-cubic-count"=>2,
                    "A-model-keys" if e.message.contains("non-finite attribute")=>67,
                    "A-model-keys" if e.message.contains("time is not finite")=>4,
                    _=>panic!("{} {}",e.id,e.message),
                };
                let index=e.message.split(".keys[").nth(1).map(|s|s.split(']').next().unwrap().parse::<u32>().unwrap()).unwrap_or(0);
                (code,index)
            }
        };
        println!("keytime {hz} {cubic} {code} {index} {} {} {}",hex(template.as_bytes()),hex(&input),
            hex(&expected.iter().flat_map(|t|t.to_le_bytes()).collect::<Vec<_>>()));
    }
}

use exact_game_asset::animation::CurveKey;
struct Probe {allocated:usize}
pub fn curves(){
    for track in 0..=2{
        for mode in 0..=2{
            for case in 0..=4{
                let integer=case==1;
                let width=if track==1{4}else{3};
                let factor=if mode==2{3}else{1};
                let count=if case==2{1}else{2*factor};
                let kind=if integer{5121}else{5126};
                let mut data=[0.0f32,0.117].into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>();
                for i in 0..count{
                    for j in 0..width{
                        if integer{
                            data.push((17*i+13*j)as u8);
                        }else{
                            let v=if case==3 && i>=factor{-1.0}else if case==4 && i==0{f32::INFINITY}else{(i*4+j)as f32+0.25};
                            data.extend(v.to_le_bytes());
                        }
                    }
                }
                let raw=format!(r#"{{"accessors":[{{"componentType":5126,"count":2,"type":"SCALAR","bufferView":0}},{{"componentType":{kind},"count":{count},"normalized":{integer},"type":"VEC{width}","bufferView":1}}],"bufferViews":[{{"buffer":0,"byteLength":8}},{{"buffer":0,"byteOffset":8,"byteLength":{}}}],"sampler":{{"input":0}}}}"#,data.len()-8);
                let json=gltf_json::parse(raw.as_bytes()).unwrap();
                let mut words=Vec::<u32>::new();
                let code=match curve(&json,&data,track,mode){
                    Ok(keys)=>{
                        use exact_game_clips::{Clip,Kind,Interp,Key};
                        let channel=keys.iter().map(|k|Key{
                            tick:k.tick,value:k.value,interp:match k.interpolation{
                                0=>Interp::Step,1=>Interp::Linear,_=>Interp::Cubic{out:k.out,into:k.into}
                            }
                        }).collect::<Vec<_>>();
                        let kind=if track==1{Kind::Rotation}else{Kind::Vec3};
                        let accepted=Clip::build("move",8).channel("path",kind,channel).finish().is_ok();
                        for k in keys{
                            words.extend([k.tick,k.interpolation]);
                            for v in [k.value,k.out,k.into]{words.extend(v.map(f32::to_bits));}
                        }
                        println!("channel {track} {accepted} {}",hex(&words.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>()));
                        0
                    },
                    Err(e) if e.id=="A-model-cubic-sign"=>2,
                    Err(e) if e.message.contains("non-finite attribute")=>67,
                    Err(e) if e.message.contains("output kind or count")=>1,
                    Err(e)=>panic!("{} {}",e.id,e.message),
                };
                println!("curves {track} {mode} {code} {} {} {}",hex(raw.as_bytes()),hex(&data),hex(&words.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()));
            }
        }
    }
}

fn curve(json:&Json,bin:&[u8],track:usize,interpolation:u32)->Result<Vec<CurveKey>>{
    let ticks=vec![0u32,7];
    let s=json.get("sampler");
    let location="sampler".to_string();
    let output=Accessor::read(json,bin,1).unwrap();
    #[cfg(debug_assertions)]
    let mut budget=Probe{allocated:0};
