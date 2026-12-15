use exact_game_scene::*;
fn main() {
    let mut bytes = Vec::new();
    let mut n = 0;
    let mut x = 0xbad5eed_u32;
    for name in ["", "walk", "run", "gait", "clip-be7b4a22a7740d14", "clip-a530dd7e19b682cf",
                 "field", "moth", "wall.west", "west/light", "a/b.2", "é", "雪", "a\0b"]
        .into_iter().map(str::to_string).chain((0..64).map(|_|{
            x=x.wrapping_mul(1664525).wrapping_add(1013904223); format!("k{x}")
        })) {
        let id=SceneId::named(&name).0;
        assert_eq!(id,PrefabId::named(&name).0);
        bytes.extend(id.to_le_bytes());
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend(name.as_bytes());
        n+=1;
    }
    emit("names", &bytes, n);
    bundles(); probes(); headers();
}
fn emit(tag:&str, bytes:&[u8], n:usize) {
    print!("{tag} {n} ");
    for b in bytes {print!("{b:02x}");}
    println!();
}

include!(env!("LEAVES"));
use exact_game_core::{data, Registration, RollKey};
fn bundles(){
    let raw=std::fs::read_to_string("scene/tests/field.bundle.hex").unwrap();
    let raw=raw.trim();
    let bytes:Vec<_>=(0..raw.len()).step_by(2).map(|i|u8::from_str_radix(&raw[i..i+2],16).unwrap()).collect();
    let scene=data::decode::<Scenes>(&bytes).unwrap();
    assert_eq!(data::encode(scene.bundle()),bytes);
    let mut stream=Vec::new();
    for n in [scene.bundle().format,scene.bundle().hz,scene.bundle().schemas.len() as u32,
              scene.bundle().parts.len() as u32,scene.bundle().tables.len() as u32,bytes.len() as u32]{
        stream.extend(n.to_le_bytes());
    }
    stream.extend(&bytes);
    for end in 0..=bytes.len(){
        stream.push(data::decode::<Scenes>(&bytes[..end]).is_ok() as u8);
    }
    emit("bundle",&stream,bytes.len()+1);
    let mut d=Vec::new();
    for at in [8,20]{
        let mut b=bytes.clone();
        b[at..at+4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(data::decode::<Scenes>(&b).is_err());
        d.extend((b.len() as u32).to_le_bytes());d.extend(b);
    }
    emit("corrupt",&d,2);
    let mut d=vec![];
    for id in [0,1,u64::MAX].into_iter().chain(scene.bundle().parts.iter().map(|p|p.id)){
        d.extend(id.to_le_bytes());
        d.extend(scene.part(id).map_or(u32::MAX,|v|v as u32).to_le_bytes());
    }
    let mut ids=(scene.bundle().parts.len() as u32).to_le_bytes().to_vec();
    for p in &scene.bundle().parts {ids.extend(p.id.to_le_bytes());}
    ids.extend(d);
    emit("search",&ids,scene.bundle().parts.len()+3);
}
fn probes(){
    let mut d=vec![];
    let mut n=0;
    for path in ["west/light","a/b.2","wall.west","123","2x","a..b","a/","/a","é","_1","a-b",""]
        .into_iter().map(str::to_owned).chain(["x".repeat(256),"x".repeat(257),"x/".repeat(32)+"a",
         "x/".repeat(33)+"a","a.".repeat(15)+"z","a.".repeat(16)+"z"]){
        d.extend((path.len() as u32).to_le_bytes());
        d.push(is_path(&path) as u8);
        let key=Key(data::fnv1a(path.as_bytes()));
        for w in key.words(){d.extend(w.to_le_bytes());}
        d.extend(path.as_bytes());n+=1;
    }
    emit("paths",&d,n);
    let mut d=vec![];
    for a in ["lamp","rich.1","b","a","c","雪",""]{
        for b in ["aa","d","lampx","雪",""]{
            d.extend([a.len() as u8,b.len() as u8,distance(a.as_bytes(),b.as_bytes()) as u8]);
            d.extend(a.as_bytes());d.extend(b.as_bytes());
        }
    }
    emit("distance",&d,35);
}
fn headers(){
    let reg=Registration::new();
    let mut d=vec![];
    let rate=reg.tick_rate();
    for (format,hz) in [(1,rate),(0,rate),(1,0),(2,77)]{
        let bundle=Bundle{format,hz,schemas:vec![],parts:vec![],tables:vec![]};
        let status=resolve::<()>(Scenes::new(bundle),&reg).err().map_or(0,|f|f.data.code[1..].parse::<u32>().unwrap());
        for v in [format,hz,rate,status]{d.extend(v.to_le_bytes());}
    }
    emit("header",&d,4);
}
