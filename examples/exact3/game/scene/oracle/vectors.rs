include!("receipts.rs");
use exact_game_scene::*;
fn main() {
    receipts();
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
        bytes.extend((u32::try_from(name.len()).expect("length exceeds the target format")).to_le_bytes());
        bytes.extend(name.as_bytes());
        n+=1;
    }
    emit("names", &bytes, n);
    bundles(); probes(); headers(); index_cases(); lantern();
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
    decoded_fields(scene.bundle(),&bytes);
    let mut stream=Vec::new();
    for n in [scene.bundle().format,scene.bundle().hz,u32::try_from(scene.bundle().schemas.len()).expect("length exceeds the target format"),
              u32::try_from(scene.bundle().parts.len()).expect("length exceeds the target format"),u32::try_from(scene.bundle().tables.len()).expect("length exceeds the target format"),u32::try_from(bytes.len()).expect("length exceeds the target format")]{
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
        d.extend((u32::try_from(b.len()).expect("length exceeds the target format")).to_le_bytes());d.extend(b);
    }
    emit("corrupt",&d,2);
    let mut d=vec![];
    for id in [0,1,u64::MAX].into_iter().chain(scene.bundle().parts.iter().map(|p|p.id)){
        d.extend(id.to_le_bytes());
        d.extend(scene.part(id).map_or(u32::MAX,|v|u32::try_from(v).expect("value exceeds the target format")).to_le_bytes());
    }
    let mut ids=(u32::try_from(scene.bundle().parts.len()).expect("length exceeds the target format")).to_le_bytes().to_vec();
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
        d.extend((u32::try_from(path.len()).expect("length exceeds the target format")).to_le_bytes());
        d.push(is_path(&path) as u8);
        let key=Key(data::fnv1a(path.as_bytes()));
        for w in key.words(){d.extend(w.to_le_bytes());}
        d.extend(path.as_bytes());n+=1;
    }
    emit("paths",&d,n);
    let mut d=vec![];
    for a in ["lamp","rich.1","b","a","c","雪",""]{
        for b in ["aa","d","lampx","雪",""]{
            d.extend([u8::try_from(a.len()).expect("length exceeds the target format"),u8::try_from(b.len()).expect("length exceeds the target format"),u8::try_from(distance(a.as_bytes(),b.as_bytes())).expect("value exceeds the target format")]);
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

struct KeyGame;
impl exact_game_core::Game for KeyGame {
    type Args=();
    fn registration()->Registration{
        register(Registration::new()).supplied::<Scenes>(resolve::<()>)
    }
    fn setup(_: &mut exact_game_core::World,_:&()){}
    fn tick(_: &mut exact_game_core::World,_:&exact_game_core::Input,_:&()){}
}
fn index_cases(){
    use exact_game_core::{Content,Identity,Sim,Component};
    let paths=["west","west/light","wall.west","gate","a","b","c","x","lantern"];
    let make=|name:&&str|Part{id:SceneId::named(name).0,prefab:false,params:0,
        nodes:vec![Node{key:Some(data::fnv1a(name.as_bytes())),parent:u32::MAX,first:0,count:0}],
        paths:vec![],rows:vec![],holes:vec![]};
    let mut parts:Vec<_>=paths.iter().map(make).collect();
    parts.sort_by_key(|p|p.id);
    let bundle=Bundle{format:FORMAT,hz:Registration::new().tick_rate(),schemas:vec![],parts,tables:vec![]};
    let source=Content::default();
    let digest=source.add(data::encode(&bundle));
    let mut sim=Sim::new_with::<KeyGame>((),7,Identity::default(),&source,&[(Scenes::ID,digest)]).unwrap();
    let mut d=vec![];
    let mut n=0;
    sim.edit(|w|{
        let mut present=[None;9];
        for step in [0,1,2,3,4,5,6,7,8,9,-1,-4,-7,-5,-2,2,5,7,4,1,-8,-9,-3,-6,0]{
            let mut id=0u64;
            let mut key=0u64;
            if step!=0 {
                let i=i32::abs(step) as usize-1;
                let path=paths[i];
                key=data::fnv1a(path.as_bytes());
                let e=if step>0{
                    w.spawn_scene(SceneId::named(path)).unwrap();
                    let e=of(w).keyed(path).unwrap();
                    present[i]=Some(e);
                    e
                }else{
                    let e=present[i].take().unwrap();
                    w.despawn(e);
                    e
                };
                id=u64::from(e.index)|(u64::from(e.generation)<<32);
            }
            let conflict=if step>0{
                let path=paths[step as usize-1];
                let err=w.spawn_scene(SceneId::named(path)).unwrap_err();
                err.0.data.code[1..].parse::<u32>().unwrap()
            }else{0};
            d.extend(conflict.to_le_bytes());
            let keys=of(w);
            d.push(if step>0{1}else if step<0{2}else if n==0{0}else{3});
            d.extend(id.to_le_bytes());d.extend(key.to_le_bytes());
            d.extend((u32::try_from(keys.len()).expect("length exceeds the target format")).to_le_bytes());
            for name in paths{
                let v=keys.keyed(name);
                d.extend(data::fnv1a(name.as_bytes()).to_le_bytes());
                d.push(v.is_some() as u8);
                let e=v.unwrap_or_default();
                d.extend(e.index.to_le_bytes());d.extend(e.generation.to_le_bytes());
            }
            n+=1;
        }
    });
    emit("index",&d,n);
}

// Project the decoded Rust fields in schema order. This stream is independent
// of the canonical bytes, so a byte-for-byte copy cannot satisfy the test.
fn decoded_fields(b:&Bundle, bytes:&[u8]){
    let mut fields=Vec::<u8>::new();
    macro_rules! f { ($k:expr,$v:expr)=>{{fields.push($k);fields.extend(($v as u64).to_le_bytes());}} }
    macro_rules! vs { ($k:expr,$v:expr)=>{{f!(3,$v.len());for &x in &$v{f!($k,x);}}} }
    f!(3,b.format);f!(3,b.hz);
    f!(3,b.schemas.len());
    for s in &b.schemas{f!(4,s.id);vs!(1,s.shape);}
    f!(3,b.parts.len());
    for p in &b.parts{
        f!(4,p.id);f!(0,p.prefab);f!(4,p.params);
        f!(3,p.nodes.len());
        for n in &p.nodes{
            f!(0,n.key.is_some());if let Some(k)=n.key{f!(4,k);}
            f!(3,n.parent);f!(3,n.first);f!(2,n.count);
        }
        f!(3,p.paths.len());
        for x in &p.paths{f!(3,x.node);vs!(1,x.path);}
        f!(3,p.rows.len());
        for x in &p.rows{f!(2,x.column);vs!(1,x.bytes);}
        f!(3,p.holes.len());
        for h in &p.holes{
            f!(3,h.row);vs!(3,h.path);
            match h.source{
                Source::Node(i)=>{f!(3,0);f!(3,i);}
                Source::Root=>f!(3,1),
                Source::Param(i)=>{f!(3,2);f!(3,i);}
            }
        }
    }
    f!(3,b.tables.len());
    for t in &b.tables{
        f!(4,t.row);vs!(4,t.keys);vs!(3,t.at);vs!(3,t.order);vs!(1,t.rows);
    }
    let mut seeded=b.clone();
    seeded.hz=seeded.hz.wrapping_add(1);
    let mut data=(u32::try_from(bytes.len()).expect("length exceeds the target format")).to_le_bytes().to_vec();
    data.extend(bytes);data.extend(data::encode(&seeded));data.extend(&fields);
    emit("fields",&data,fields.len()/9);
}

include!(env!("SCENE_EXAMPLE"));

fn lantern(){
    use exact_game_core::{Game,data::Writer};
    use exact_game_lantern_field::{authored::Authored,LanternField};
    let (b,r,_)=example::digests();
    assert_eq!((b,r),(0x78b1_bd51_91fe_cc18,0x2f56_275f_5773_2455));
    let bytes=field::bundle();
    let bundle:Bundle=data::decode(&bytes).unwrap();
    let scenes=resolve::<Authored>(Scenes::new(bundle),&LanternField::registration()).unwrap();
    let mut cases=vec![];
    for (p,part) in scenes.bundle().parts.iter().enumerate(){
        for i in 0..part.rows.len(){
            let literal=scenes.literal(p,i);
            let mut out=Writer::new();
            let mut fill=vec![];
            let mut spans=vec![];
            scenes.assemble(p,i,&mut out,|source,w|{
                let offset=w.as_bytes().len()-fill.len();
                let start=w.as_bytes().len();
                w.u32(u32::MAX);w.raw(&data::encode(&source));
                fill.extend_from_slice(&w.as_bytes()[start..]);
                spans.push((offset,fill.len()));
            });
            for n in [literal.len(),fill.len(),spans.len()]{cases.extend(u32::try_from(n).unwrap().to_le_bytes());}
            for (offset,end) in spans{
                cases.extend((u32::try_from(offset).expect("value exceeds the target format")).to_le_bytes());cases.extend((u32::try_from(end).expect("value exceeds the target format")).to_le_bytes());
            }
            cases.extend(literal);cases.extend(fill);cases.extend(out.as_bytes());
        }
    }
    let n=scenes.bundle().parts.iter().map(|p|p.rows.len()).sum();
    let mut stream=b.to_le_bytes().to_vec();stream.extend(r.to_le_bytes());
    stream.extend((u32::try_from(bytes.len()).expect("length exceeds the target format")).to_le_bytes());stream.extend(&bytes);stream.extend(cases);
    emit("lantern",&stream,n);
    let mut d=vec![];let mut count=0;
    let good=key_texts(b,["lamp","rich.1","b","a","c"]);
    let mut inputs=vec![key_texts(b^1,["lamp"]),b"not texts".to_vec()];
    for i in 0..=good.len(){inputs.push(good[..i].to_vec());}
    let mut bad=good.clone();bad[16]=0xff;inputs.push(bad);
    for v in inputs{
        let owner=Scenes::new(scenes.bundle().clone());
        let first=owner.name_keys(&v);
        let second=owner.name_keys(&v);
        d.extend((u32::try_from(v.len()).expect("length exceeds the target format")).to_le_bytes());d.extend(b.to_le_bytes());
        d.extend([first as u8,second as u8]);d.extend(v);count+=1;
    }
    emit("sidecars",&d,count);
}
