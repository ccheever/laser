// Compiled twice. The stock binary emits the small replay corpus without
// linking K. The stress binary checks the larger stream as it is generated.
use exact_game_core::{Data, Identity};
use exact_game_core::data::{self, Reader, Writer, DecodeError, Seq, Str, Named, Printed};
#[cfg(stress)]
include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));

#[derive(Clone, Data)]
#[data(name="packet.π")]
enum Packet {
    Idle,
    #[data(tag=7)]
    Text(#[data(owned,tag=4)] String, #[data(owned)] Vec<u8>),
    Point { pair:[f32;2], alive:bool, rank:Option<u16> },
    Fixed(Str<3>,Seq<u16,2>),
    #[data(tag=4294967295)]
    Nested(#[data(owned)] Vec<String>),
}
#[derive(Clone, Copy, Data)]
struct Scalars(u8, u16, u32, u64, i8, i16, i32, i64, f32, f64, bool);
#[derive(Clone,Copy,Data)]
#[data(name="version")]
struct Prior { #[data(tag=7)] a:u32, b:bool, c:u16 }
#[derive(Clone,Copy,Data)]
#[data(name="version",retired=[8])]
struct Current { #[data(tag=9)] c:u16, #[data(default,tag=2)] d:u64, #[data(tag=7)] a:u32 }
#[derive(Clone,Copy,Data)]
#[data(name="version")]
struct Required { #[data(tag=7)] a:u32, b:bool, c:u16, d:u8 }
#[derive(Clone,Copy,Data)]
#[data(name="version")]
struct Removed { #[data(tag=7)] a:u32 }
#[derive(Clone,Copy,Data)]
#[data(name="version")]
struct Different { #[data(tag=7)] a:u8 }

fn hex(bytes:&[u8])->String {
    bytes.iter().map(|x|format!("{x:02x}")).collect()
}
fn shape<T:Data>()->Vec<u8> {
    let mut w=Writer::new();
    T::shape().encode(&mut w);
    w.into_bytes()
}
fn error(e:DecodeError)->(u32,u32,u32,u64,u32) {
    use DecodeError::*;
    match e {
        End{at}=>(1,at as _,0,0,0),
        Invalid{at,what}=>(2,at as _,match what {
            "a bool"=>1,"a length within the bytes"=>2,"a count within the bytes"=>3,
            "UTF-8"=>4,"the end of the value"=>5,
            "a growing list whose items encode to at least one byte"=>12,_=>panic!("{what}")},0,0),
        UnknownField{ty,tag}=>(3,0,0,ty,tag),
        MissingField{ty,tag}=>(4,0,0,ty,tag),
        UnknownVariant{ty,tag}=>(5,0,0,ty,tag),
        TooLong{capacity,len}=>(6,capacity as _,len as _,0,0),
        Reshaped{ty}=>(7,0,0,ty,0),
    }
}
fn evolve<T:Data>() {
    let mut wire=data::Wire::default();
    let bytes=data::encode(&Prior{a:0x89abcdef,b:true,c:0x4321});
    let mut pos=0;
    let result=Prior::shape().evolved(&T::shape(),data::fnv1a(b"version"),&mut wire).and_then(|_|{
        let mut r=Reader::evolving(&bytes,&wire);
        let value=T::decode(&mut r);
        pos=r.position();
        value
    });
    let (code,_,_,ty,tag)=result.as_ref().err().map(|e|error(e.clone())).unwrap_or_default();
    println!("E {} {} {} {code} {ty} {tag} {pos} {}",hex(&shape::<Prior>()),hex(&shape::<T>()),hex(&bytes),hex(&result.map(|v|data::encode(&v)).unwrap_or_default()));
}
fn advance(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}
fn cases<T:Data+Named>(values:&[T],marks:&[u32],seed:&mut u64,n:usize)->usize {
    let wire=shape::<T>();
    let samples:Vec<_>=values.iter().map(data::encode).collect();
    #[cfg(not(stress))]
    println!("S {} {} {}",T::NAME,hex(&wire),marks.iter().map(u32::to_string).collect::<Vec<_>>().join(","));
    #[cfg(stress)]
    let (graph,words,handle)={
        let mut g=ffi::gdr_graph().unwrap();
        let mut words=vec![0;12+wire.len()*8];
        let s=ffi::gdr_declare(&mut g,&mut words,&mut [],&wire,&[],&[],&[],&[],marks).unwrap();
        assert_eq!(s.code,0,"{}",T::NAME);
        (g,words,s.shape)
    };
    let mut inputs=vec![];
    for v in &samples {
        for i in 0..=v.len(){inputs.push(v[..i].to_vec());}
        for i in 0..v.len(){for mask in [1,255]{let mut b=v.clone();b[i]^=mask;inputs.push(b);}}
        let mut trailing=v.clone();trailing.push(0);inputs.push(trailing);
    }
    #[cfg(stress)]
    if T::NAME=="Scalars" || T::NAME=="packet.π" {
        // Pass raw values to the reader, including noncanonical NaN payloads.
        let small=[0u32,0x80000000,0x7f800000,0xff800000,0x7fc00001,0x7f800001,1,0x80000001];
        let wide=[0u64,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8020000000000,0x7ff0000000000001,1,0x8000000000000001];
        for (i,x) in small.iter().enumerate() {
            for y in 0..small.len() {
                let mut b=if T::NAME=="Scalars" {samples[0].clone()}else{samples[3].clone()};
                if T::NAME=="Scalars" {
                    b[30..34].copy_from_slice(&x.to_le_bytes());
                    b[34..42].copy_from_slice(&wide[y].to_le_bytes());
                }else{
                    b[4..8].copy_from_slice(&small[i].to_le_bytes());
                    b[8..12].copy_from_slice(&small[y].to_le_bytes());
                }
                inputs.push(b);
            }
        }
    }
    let count=inputs.len()+n;
    for i in 0..count {
        let mut b=samples[(advance(seed)>>32) as usize%samples.len()].clone();
        if i<inputs.len(){b=inputs[i].clone();}
        else {
            let x=advance(seed);
            let at=(x>>32) as usize%b.len().max(1);
            match i%8 {
                0=>b.truncate(at),
                1=>b.extend(x.to_le_bytes()),
                2=>for byte in &mut b {*byte=(advance(seed)>>32) as u8},
                3 if b.len()>=4=>b[..4].copy_from_slice(&((i/8%256) as u32).to_le_bytes()),
                4=>{for v in &mut b[at..]{*v=(advance(seed)>>32) as u8;}},
                5 if b.len()>=4=>b[..4].copy_from_slice(&(x as u32).to_le_bytes()),
                _ if !b.is_empty()=>b[at]=x as u8,_=>()
            }
        }
        let mut r=Reader::new(&b);
        let value=T::decode(&mut r);
        let pos=r.position();
        let mut skip=Reader::new(&b);
        let skipped=T::skip(&mut skip);
        let err=value.as_ref().err().cloned().map(error).unwrap_or_default();
        assert_eq!(err,skipped.err().map(error).unwrap_or_default());
        assert_eq!(pos,skip.position());
        let canonical=value.map(|v|data::encode(&v)).unwrap_or_default();
        #[cfg(not(stress))]
        println!("V {} {} {} {} {} {pos} {}:{}",err.0,err.1,err.2,err.3,err.4,hex(&b),hex(&canonical));
        #[cfg(stress)] {
            let mut events=[ffi::GdrValue::default();128];
            let d=ffi::gdr_decode(graph,&words,handle,&b,false,&mut events).unwrap();
            let s=ffi::gdr_skip(graph,&words,handle,&b).unwrap();
            for got in [d,s] {
                assert_eq!(((got.code,got.at,got.why,got.ty,got.tag),got.pos as usize),(err,pos),"{} #{i} {b:?}",T::NAME);
            }
            let mut current=[0;256];
            let mut offsets=[0;128];
            let e=ffi::gdr_evolve(graph,&words,&[],handle,handle,&b,&mut current,&mut offsets).unwrap();
            assert_eq!(((e.code,e.at,e.why,e.ty,e.tag),e.read as usize),(err,pos),"migrate {} #{i} {b:?}",T::NAME);
            if d.code==0 {
                assert_eq!(&current[..e.written as usize],canonical,"migrate {} #{i} {b:?}",T::NAME);
                let mut dst=[0;256];
                let w=ffi::gdr_encode(graph,&words,handle,&events,d.count,&b,&mut dst).unwrap();
                assert_eq!(w.code,0,"{} #{i} {b:?}",T::NAME);
                assert_eq!(&dst[..w.pos as usize],canonical,"{} #{i} {b:?}",T::NAME);
            }
        }
    }
    count
}
include!(concat!(env!("TMPDIR"),"/generated.rs"));
fn main(){
    let mut seed=0x33475dd0ca11u64;
    let n=if cfg!(short){512}else if cfg!(stress){250000}else{5};
    let mut total=cases(&[Identity{logic:257,content:42},Identity{logic:u64::MAX,content:0}],&[],&mut seed,n);
    let mut marks=[u32::MAX;16];
    for (i,x) in [(1,0),(2,1),(6,0),(12,0),(13,3),(14,2)]{marks[i]=x;}
    let mut marks=marks.to_vec();
    marks.extend([0,u32::MAX,u32::MAX]);
    let mut seq=Seq::new();seq.push(1).unwrap();seq.push(65535).unwrap();
    total+=cases(&[Packet::Idle,Packet::Text("é🌲".into(),vec![0,255]),Packet::Text("".into(),vec![]),
        Packet::Point{pair:[-0.,f32::NAN],alive:true,rank:Some(65535)},Packet::Point{pair:[1.,-1.],alive:false,rank:None},
        Packet::Fixed(Str::new("abc").unwrap(),seq),Packet::Nested(vec!["".into(),"a".into()])],&marks,&mut seed,n);
    total+=cases(&[Scalars(0,65535,13,u64::MAX,-2,-3,-4,-5,-0.,f64::NAN,true)],&[],&mut seed,n);
    total+=cases(&[Prior{a:123,b:false,c:31}],&[],&mut seed,n);
    total+=generated(&mut seed);
    if cfg!(stress){println!("checked {total}");return}
    for (tag,fp) in Packet::PRINTS {println!("P {tag} {fp} {}",data::variant_id(data::fnv1a(Packet::NAME.as_bytes()),*tag));}
    evolve::<Current>();evolve::<Required>();evolve::<Removed>();evolve::<Different>();
}
