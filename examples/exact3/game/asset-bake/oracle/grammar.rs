// Fresh inputs for text, manifests, embedded glTF and KTX2. Stock
// private reader modules are copied verbatim beside this file.
#![allow(dead_code)]
mod gltf_json;
mod gltf_accessor;
mod gltf_document;
mod ab_bridge { include!(concat!(env!("S"),"/abi/bake.rs")); }
mod settings {
    use super::ab_bridge;
    use exact_game_asset::{Sampling,model_picture::Encoding};
    use exact_game_asset_bake::{Fault, settings::{Manifest, Settings, PictureEncodings}};
    include!("adapter/settings.rs");
}
use exact_game_asset_bake::{settings as stock,compress};
use gltf_json::Json;
include!("messages.rs");
include!("grammar_helpers.rs");

struct Seed(u32);
impl Seed {
    fn next(&mut self)->u32{
        self.0=self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0>>8
    }
    fn index(&mut self,n:usize)->usize{self.next()as usize%n}
    fn choose<'a>(&mut self,parts:&'a [&str])->&'a str{parts[self.index(parts.len())]}
    fn break_one(&mut self,b:&mut Vec<u8>,i:usize){
        if b.is_empty(){return;}
        let at=self.index(b.len());
        match self.next()%10 {
            0=>b.truncate(at),
            1=>b[at]=i as u8,
            2=>b[at]^=1<<(self.next()%8),
            3=>b.insert(at,b'\n'),
            4=>b.extend_from_slice(&[0xff]),
            _=>(),
        }
    }
    fn sidecar(&mut self,manifest:bool)->String{
        let mut text=String::new();
        for _ in 0..self.index(5){
            let head=if manifest{self.choose(&["layer","layer","pool","limit","delivered","pictures","filter","picturs"])}
                else{self.choose(&["grid","rect","filter","tiles","glyphs","keepers","pack-pcm","group","aseprite","grop"])};
            text.push_str(head);
            let number=self.choose(&["0","1","2","4096","16384","16385","-1","+3","4294967295","4294967296","9223372036854775808"]);
            let tail=match head{
                "pictures"=>self.choose(&[" rgba8"," astc8x8 bc7 rgba8"," bad"," bc7 bc7",""]),
                "filter"=>self.choose(&[" nearest"," linear"," smooth","\"x\""]),
                "tiles"|"glyphs"|"pack-pcm"=>"",
                "grid"=>self.choose(&[" 1 2"," 0 1"," 4294967296 4"]),
                "aseprite"=>self.choose(&[" \"x\" \"start\""," \"x\""," \"\" \"\""]),
                "rect"=>self.choose(&[" \"a\" 0 1 2 3"," \"b\" 1 0 4 3 pivot -1 2"," \"a\" 0 1 0 2"]),
                "group"|"grop"=>self.choose(&[" \"\""," \"art//a\""," \"雪\""," \"a"," \"a\\\"b\""]),
                _=>{
                    if head=="delivered" && self.next()%2==0{text.push_str(" \"game\"");}
                    text.push(' ');
                    number
                }
            };
            text.push_str(tail);
            text.push_str(self.choose(&["\n","\r\n","\n\n"," // hi\n","\t\n"," ","\0\n"]));
        }
        text
    }
}

fn tree(src:&[u8],doc:bool)->Result<(Vec<u32>,Vec<u8>,Vec<u8>),&'static str>{
    let mut rows=vec![0;1024];
    let mut text=vec![0;src.len()];
    let mut bytes=vec![];
    let mut info=[0;2];
    loop{
        let c=if doc{ab_bridge::ab_document(src,&mut rows,&mut text,&mut bytes,&mut info)}
            else{ab_bridge::ab_json(src,&mut rows,&mut text)}.unwrap();
        match c{
            0=>{
                if info[0]!=0{bytes=src[info[0]as usize..][..info[1]as usize].to_vec();}
                else{bytes.truncate(info[1]as usize);}
                rows.truncate(rows[7]as usize);
                let end=rows.chunks_exact(6).map(|r|r[3].max(if r[0]==4{r[5]}else{0})).max().unwrap();
                text.truncate(end as usize);
                return Ok((rows,text,bytes));
            }
            255=>rows.resize(rows.len()*2,0),
            254=>bytes.resize(info[1] as usize,0),
            c=>return Err(MESSAGES[c as usize]),
        }
    }
}
fn expected(j:Json,data:&[u8])->(Vec<u32>,Vec<u8>,Vec<u8>){
    let mut t=vec![0;6];
    let mut text=vec![];
    tape(&j,"",&mut t,&mut text);
    (t,text,data.to_vec())
}
const KTX_FIX:&str="export uncompressed top-left KTX2 with complete ASTC 4x4, ASTC 8x8, or BC7 mips for 256/512/1024";
fn ktx(src:&[u8])->Result<(u32,Vec<u8>),String>{
    let mut info=[0;2];
    let mut bytes=vec![];
    loop{
        match ab_bridge::ab_ingest_ktx2(src,true,&mut info,&mut bytes).unwrap(){
            0=>return Ok((info[0],bytes)),
            254=>bytes.resize(info[1]as usize,0),
            code=>{
                let (mut msg,mut fix,mut n)=([0;192],[0;128],[0;2]);
                assert!(ab_bridge::ab_texture_fault(100+code,0,0,&[],&mut msg,&mut fix,&mut n).unwrap());
                assert_eq!(&fix[..n[1]as usize],KTX_FIX.as_bytes());
                return Err(String::from_utf8(msg[..n[0]as usize].to_vec()).unwrap());
            }
        }
    }
}

fn main(){
    let mut rng=Seed(0x0c121d88);
    let levels:Vec<Vec<u8>>=(0..9).map(|m|{
        let side=(256usize>>m).div_ceil(8);
        vec![m as u8;side*side*16]
    }).collect();
    let image=build_ktx2(172,256,256,9,0,Some(b"rd\0"),&levels);
    let mut pass=[0usize;5];
    for i in 0..1_000_000 {
        let input=rng.sidecar(false);
        let answer=stock::settings(&input);
        assert_eq!(settings::settings(&input),answer,"settings {i}: {input:?}");
        pass[0]+=answer.is_ok() as usize;
        let input=rng.sidecar(true);
        let answer=stock::manifest(&input);
        assert_eq!(settings::manifest(&input),answer,"manifest {i}: {input:?}");
        pass[1]+=answer.is_ok() as usize;
        let atom=rng.choose(&["null","false","true","-0","1e-09","5e-324","0.1",r#""\uD83D\uDC08""#,r#""\uDD00""#,"1e309","{}","[]"]);
        let depth=if i%128==0{63+i%3}else{rng.index(6)};
        let mut src=format!("{}{{\"a\":{atom},\"n\":{}}}{}","[".repeat(depth),rng.next(),"]".repeat(depth)).into_bytes();
        rng.break_one(&mut src,i);
        let answer=gltf_json::parse(&src).map(|v|expected(v,&[]));
        assert_eq!(tree(&src,false),answer,"json {i}: {src:?}");
        pass[2]+=answer.is_ok()as usize;
        let enc=rng.choose(&["","QQ==","AQID","AB==","!","AQI=","AA==AA=="]);
        let mut src=format!(r#"{{"buffers":[{{"byteLength":{},"uri":"data:application/octet-stream;base64,{enc}"}}]}}"#,rng.index(5)).into_bytes();
        if i%2==0{
            let n=rng.index(9);
            let json=format!(r#"{{"buffers":[{{"byteLength":{n}}}]}}"#);
            src=glb(&[(b"JSON",json.as_bytes()),(b"BIN\0",&[0;8])]);
        }
        rng.break_one(&mut src,i);
        let answer=gltf_document::read(&src).map(|(v,b)|expected(v,&b));
        assert_eq!(tree(&src,true),answer,"document {i}: {src:?}");
        pass[3]+=answer.is_ok()as usize;
        let mut texture=if i%128==0{image.clone()}else{image[..rng.index(340)].to_vec()};
        rng.break_one(&mut texture,i);
        let answer=compress::ingest_ktx2(&texture,true).map(|(e,b)|(e as u32,b)).map_err(|f|{
            assert_eq!(f.id,"A-model-picture");
            assert_eq!(f.fix,KTX_FIX);
            assert!(f.nearest.is_none());
            f.message
        });
        assert_eq!(ktx(&texture),answer,"ktx {i}: {texture:?}");
        pass[4]+=answer.is_ok()as usize;
    }
    for n in pass{println!("{n} {}",1_000_000-n);}
}
