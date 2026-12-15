// Compare the actual adapter and stock APIs in one process. Do not derive
// Data for a second copy of Drive. The stock type supplies the oracle alone.
use exact_game_core::{data,Game,Identity,Inbound,Input,InputEvent,InputKind,Player,Pointer,PointerPhase,Registration,Tick,World};
use exact_game_scenario::*;
use std::{ffi::OsString,os::unix::ffi::OsStringExt};
#[allow(dead_code,unused_imports)]
mod scenario_k { include!(concat!(env!("S"),"/abi/sc.rs")); }
include!("adapter/decode.rs");
trait KEncode {fn wire(&self)->Vec<u8>;}
impl KEncode for Drive {
    fn wire(&self)->Vec<u8>{include!(concat!(env!("S"),"/encode_block.rs"))}
}
struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration {Registration::new()}
    fn setup(_: &mut World,_:&()){}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
fn command<G:Game>(arguments:&[OsString],made:impl FnOnce()->Scenario)->Result<String,String>{
    include!(concat!(env!("S"),"/command_block.rs"))
}
struct Rng(u64);
impl Rng {
    fn next(&mut self)->u64 {
        self.0^=self.0<<13;
        self.0^=self.0>>7;
        self.0^=self.0<<17;
        self.0
    }
    fn index(&mut self,n:usize)->usize {usize::try_from(self.next()%(n as u64)).unwrap()}
    fn bytes(&mut self,n:usize)->Vec<u8> {(0..n).map(|_|self.next().to_le_bytes()[0]).collect()}
}
fn drive(r:&mut Rng,i:usize)->Vec<u8>{
    let len=match i%97 {0=>0,1=>255,_=>r.index(28)};
    let args=r.bytes(len);
    let mut d=Drive{arguments:args,seed:r.next(),identity:Identity{logic:r.next(),content:r.next()},inputs:vec![],pins:vec![]};
    let mut tag_at=None;
    for k in 0..r.index(4) {
        let name=["","x","👾\n\0\r","\u{1f}é","line\nbreak"][r.index(5)].to_owned();
        let kind=match (i/3+k)%7 {
            0=>InputKind::Pressed(name),
            1=>InputKind::Released(name),
            2=>InputKind::Axis(name,[f32::from_bits(r.next() as u32),-0.0]),
            3=>InputKind::Pointer(Pointer{position:[-1,i32::MAX],view_size:[0,u32::MAX],view:7,
                phase:[PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel][r.index(4)],ray:None}),
            4=>InputKind::Arguments(r.bytes(9)),
            5=>InputKind::Message(Inbound{topic:name,payload:r.bytes(5)}),
            _=>InputKind::Content{resource:r.next(),digest:r.next()},
        };
        let event=InputEvent{at:Tick(r.next()),player:Player(0),kind};
        if k==0 {tag_at=Some(32+len+8+data::encode(&event.at).len()+data::encode(&event.player).len());}
        d.inputs.push(DriveInput{enqueue:Tick(r.next()),event});
    }
    for _ in 0..r.index(5) {d.pins.push(DrivePin{tick:Tick(r.next()),input_cursor:r.next()});}
    let mut b=d.encode();
    let pins=b.len()-16*d.pins.len()-4;
    let at=r.index(b.len());
    match i%16 {
        0=>b.truncate(at),
        1=>b.push(0),
        2=>b[at]^=1<<r.index(8),
        3..=5=>{let off=[0,28+len,pins][i%16-3]; b[off..off+4].copy_from_slice(&u32::MAX.to_le_bytes());}
        6=>if let Some(tag)=tag_at {b[tag]=(i/16) as u8;},
        7=>{let n=r.index(140); b=r.bytes(n);}
        8=>{b.remove(at);}
        9=>b.insert(at,0xff),
        10=>{let off=[0,28+len,pins][r.index(3)];let n=u32::try_from(b.len()-off-4).unwrap(); b[off..off+4].copy_from_slice(&n.to_le_bytes());}
        11=>if let Some(tag)=tag_at {b[tag..].fill(0xff);},
        _=>{}
    }
    b
}
fn main(){
    let seed=0x5eed_2311_00ab_cdefu64;
    let mut r=Rng(seed);
    let mut counts=[0usize;6];
    let mut fields=0;
    for bits in [0,0x80000000,0x7f800000,0xff800000,0x7fc00102,1,0x7f7fffff,0x3dcccccd,0x4f800000]
        .into_iter().chain((0..4096).map(|_|r.next() as u32)) {
        let mut dst=[0;64];
        let n=scenario_k::sc_observe_value(1,u64::from(bits),0,&mut dst).unwrap();
        let expected=f32::from_bits(bits).to_string();
        assert_eq!(&dst[..n as usize],expected.as_bytes(),"observation field {bits:08x}");
        fields+=1;
    }
    let words=["uninterrupted","loaded","restarted","write","run","","\r","\0","A\nB","ß","💡"];
    for i in 0..1_000_000usize {
        let input=drive(&mut r,i);
        let stock=data::decode::<Drive>(&input).map(|d|d.encode()).map_err(|e|e.to_string());
        for windowed in [false,true] {
            let k=if windowed {read_drive(&input,true)} else {decode_drive(&input)};
            let actual=k.map(|d|d.wire());
            assert_eq!(stock,actual,"seed {seed} iteration {i} windowed {windowed} input {input:02x?}");
        }
        counts[usize::from(stock.is_err())]+=1;
        let mut mode=words[r.index(words.len())].as_bytes().to_vec();
        match i%10 {
            0=>mode.push((i/10) as u8),
            1=>mode.extend(r.bytes(8)),
            2=>mode.truncate(r.index(mode.len()+1)),
            3=>mode.extend_from_slice(words[r.index(words.len())].as_bytes()),
            4=>{let len=r.index(64);mode=r.bytes(len);}
            5 if i%4096==5=>mode.resize(65536,0x20),
            _=>{}
        }
        let history=std::str::from_utf8(&mode).ok().and_then(History::named).map_or(u32::MAX,|h|h as u32);
        assert_eq!(history,scenario_k::sc_history(&mode).unwrap(),"history {seed}/{i} {mode:02x?}");
        counts[2+usize::from(history==u32::MAX)]+=1;
        let mut args=vec![OsString::from_vec(mode),OsString::from("absent\nfile"),OsString::from("extra")];
        args.truncate(if i%4==0 {r.index(4)} else {2});
        let make=||Scenario::named("missing");
        let expected=drive_command::<Empty>(&args,make);
        let actual=command::<Empty>(&args,make);
        assert_eq!(expected,actual,"command {seed}/{i} {args:?}");
        counts[4+usize::from(expected.as_ref().is_err_and(|s|s.starts_with("usage:")))]+=1;
    }
    println!("{{\"seed\":{seed},\"display\":{fields},\"drive\":[{},{}],\"history\":[{},{}],\"command\":[{},{}]}}",
             counts[0],counts[1],counts[2],counts[3],counts[4],counts[5]);
}
