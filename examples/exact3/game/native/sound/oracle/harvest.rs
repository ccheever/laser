use super::*;
use std::fmt::Write;
include!("mix.rs");
#[test]
fn vectors(){
    let mut v=String::new();
    for n in 0..=5 {
        let (mut tx,mut rx)=ring::ring(n,None);
        let mut cap=0;
        while tx.send(cap).is_ok(){cap+=1;}
        writeln!(v,"pub fn test_ring_{n}() -> bool:\n\tif ns_capacity({n})!={cap}: return false").unwrap();
        for j in 0..=cap{
            let got=rx.recv();
            let sent=tx.send(j);
            writeln!(v,"\tif ns_recv(taken:{j},sent:{})!={}: return false",cap+j,got.is_some()).unwrap();
            writeln!(v,"\tif ns_send(sent:{},taken:{},cap:{cap},waits:false,frees:false,alone:false)!={}: return false",cap+j,j+1,u8::from(sent.is_ok())).unwrap();
            writeln!(v,"\tif ns_slot(cursor:{},cap:{cap})!={}: return false",cap+j,got.unwrap()).unwrap();
        }
        writeln!(v,"\treturn ns_send(sent:{cap},taken:0,cap:{cap},waits:true,frees:true,alone:true)==0").unwrap();
    }
    let (mut t,mut r)=ring::ring(4,Some(Seed::Waits));
    t.send(1).unwrap();
    t.send_during(2,||{assert_eq!(r.recv(),Some(1));assert_eq!(r.recv(),None)}).unwrap();
    let spins=r.spins();
    writeln!(v,"pub fn test_wait() -> bool:\n\tif ns_recv(taken:2,sent:2): return false\n\tif ns_send(sent:1,taken:0,cap:4,waits:true,frees:false,alone:false)!=2: return false\n\treturn ns_spin({}) and not ns_spin({})",spins-2,spins-1).unwrap();
    for (i,(len,n)) in [(0,1),(31,1),(32,1),(33,1),(34,2),(34,3),(64,0),(65,u32::MAX)].into_iter().enumerate(){
        let mut bytes=[0u8;65];
        bytes[28..32].copy_from_slice(&n.to_le_bytes());
        let b=&bytes[..len];
        let hex=b.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        writeln!(v,"pub fn test_wire_{i}() -> bool:\n\treturn ns_commands(b\"{hex}\")=={}",commands(b)).unwrap();
    }
    for channels in [1,2,6]{
        for k in [1,2]{
            for flags in 0..4{
                let silent=flags&1!=0;
                let swapped=flags&2!=0;
                let mut out=vec![0.125;3*channels];
                let planar:Vec<_>=(0..12).map(|i|(i as f32-5.)/8.).collect();
                mix(&planar,&mut out,channels,k,silent,swapped);
                writeln!(v,"pub fn test_channels_{channels}_{k}_{flags}() -> bool:\n\tvar p:FixedArray[f32,12]=fixed_new()\n\tvar d:FixedArray[f32,{}]=fixed_new()",out.len()).unwrap();
                for (i,x) in planar.iter().enumerate(){writeln!(v,"\tp[{i}]={x:?}").unwrap();}
                writeln!(v,"\tfor j in 0..<d.len:\n\t\td[j]=0.125\n\tif not ns_mix(planar:p.as_slice(),edit dst:d.as_mut_slice(),channels:{channels},stride:{k},silent:{silent},swap:{swapped},suspended:false): return false").unwrap();
                for (i,x) in out.iter().enumerate(){ writeln!(v,"\tif f32_to_bits(d[{i}])!={}: return false",x.to_bits()).unwrap(); }
                writeln!(v,"\treturn true").unwrap();
            }
        }
    }
    let recorder=Recorder::new(Some(HELD));
    let args=exact_game_web_sounding::Args{bodies:64,..Default::default()};
    let session=exact_game_native::Start::<exact_game_web_sounding::Sounding>::new(<exact_game_web_sounding::Sounding as exact_game_web::WebGame>::identity(),args).seed(exact_game_drift::SEED).session(None).unwrap();
    let mut world=exact_game_native::World::new(session,None,Box::new(())).unwrap();
    let reader=world.reader();
    let mut h=Heard::new(&exact_game_web_sounding::sounds(),reader,Box::new(recorder.clone()));
    h.hz=60;
    h.open();
    h.told();
    assert!(h.queue.as_ref().unwrap().rate.is_some());
    writeln!(v,"pub fn test_open() -> bool:\n\tif ns_told(current:1,generation:1,untagged:false,queued:true,ready:false,event:2,reported:false,panic_loss:false)!=2: return false").unwrap();
    for (i,(on,pausable)) in [(true,true),(false,true),(true,false)].into_iter().enumerate(){
        recorder.tape().pausable=pausable;
        h.suspend(on);
        let tape=recorder.tape();
        let op=if tape.paused{1}else if tape.callback.is_some(){2}else{3};
        writeln!(v,"\tif ns_record(pausable:{pausable},on:{on},active:true)!={op}: return false").unwrap();
        drop(tape);
        let called=recorder.call(4,&mut |_|{});
        writeln!(v,"\tif ns_call(format:true,paused:{},active:{},closing:{})!={}: return false",i==0,i!=2,i==2,if called{if i==2{2}else{1}}else{0}).unwrap();
    }
    h.told();
    assert!(h.queue.is_none());
    writeln!(v,"\treturn ns_told(current:1,generation:1,untagged:false,queued:true,ready:true,event:1,reported:false,panic_loss:false)==1").unwrap();
    std::fs::write(env!("VECTORS"),v).unwrap();
}
