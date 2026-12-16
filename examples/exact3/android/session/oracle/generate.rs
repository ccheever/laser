// Run against the original library. Each error carries the originating input.
use exact_android_session::{app_create,session_create,session_post_input,session_drain,runtime_vector::HwuiVectorScene};
use exact_core_plan::Links;
use std::sync::mpsc;
include!(env!("ANDROID_BINDINGS"));
include!("errors.inc");

fn main(){
    let bytes=contract::compile(include_str!("../tests/fixtures/static-text.contract")).unwrap().encode();
    let app=app_create(&bytes,"files".into(),"cache".into()).unwrap();
    let (tx,rx)=mpsc::channel();
    let mut session=session_create(&app,Links{routes:None,data:None,fetches:None,..exact_core_link::DYNAMIC},
        17,390.,720.,1.,1.,[0;24],move||{let _=tx.send(());}).unwrap();
    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let _=session_drain(&mut session).unwrap().revision.unwrap().unwrap();
    let mut seed=0x20d015ea_u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let mut totals=[0u32;5];
    totals[4]=extents(1_000_000).try_into().unwrap();
    let nums=["0","+0","-0","123.50","1.e2",".1","-3.44e-20","1e-45","-1e400","NaN","-inf","a","", "1e", " 8", "1\0", "+", "1.000000059604644775390625"];
    let labels=["","|","a\r","a\r\n","\0","β","\n0|1|0|1|ok","hello|world"];
    let wire_chart=include_bytes!("chart.bin");
    for i in 0..1_000_000u32{
        let x=nums[next() as usize%nums.len()];
        let y=nums[next() as usize%nums.len()];
        let a=match next()%7 {0=>"4294967296",1=>"+1",2=>"-1",_=>"0"};
        let label=labels[next() as usize%labels.len()];
        let s=format!("{x}|{y}|{a}|{i}|{label}\n0|0|0|0|b");
        let scene=HwuiVectorScene::decode(&[0;6],0,0,&s,false).unwrap();
        let mut rows=[0;24];
        let n=ffi::and_targets(s.as_bytes(),&mut rows,&mut [0;24]).unwrap();
        assert_eq!(n as usize,scene.hit_targets.len(),"{i} {s:?}");
        for (t,r) in scene.hit_targets.iter().zip(rows.chunks_exact(6)){
            assert_eq!([t.x.to_bits(),t.y.to_bits(),t.series_idx,t.point_idx],r[..4],"{i} {s:?}");
            assert_eq!(&t.label,&s[r[4] as usize..][..r[5] as usize],"{i} {s:?}");
        }
        totals[0]+=1;
        let mut wire=*wire_chart;
        let j=next() as usize%wire.len();
        wire[j]=next() as u8;
        let len=if i%4==0{next() as usize%wire.len()}else{wire.len()};
        let input=&wire[..len];
        let r=HwuiVectorScene::decode(input,0,0,"",false);
        let status=ffi::vector_validate_runtime_wire(input).unwrap();
        assert_eq!(r.err().unwrap_or(""),ERRORS[status as usize],"wire {i} {input:?}");
        totals[1]+=1;
        let mut digest=[b'0';65];
        for b in digest.iter_mut(){*b=b"0123456789abcdef"[(next()%16) as usize]}
        digest[(next()%64) as usize]=if i%2==0{b'f'}else{(next()%128) as u8};
        let text=std::str::from_utf8(&digest[..if i%5==0{(next()%66) as usize}else{64}]).unwrap();
        let mut id=[0u8;32];
        let ok=ffi::and_digest(text.as_bytes(),&[],false,&mut id,&mut[0;32]).unwrap()==0;
        assert_eq!(exact_delivery::decode_hex(text),ok.then_some(id),"{i} {text:?}");
        totals[2]+=1;
        let mut msg=next().to_le_bytes().to_vec();
        msg[0]=match i%4 {0=>0,1=>1,_=>i as u8};
        msg.extend(next().to_le_bytes());
        let msg=&msg[..next() as usize%9];
        let got=ffi::and_input(msg,&ffi::AndroidState::default()).unwrap();
        let code=match session_post_input(&mut session,msg) {
            Ok(_)=>1,
            Err(e) if e.starts_with("send Press")=>3,
            Err(e) if e.starts_with("send input")=>4,
            Err(e) if e.starts_with("press a node")=>0,
            Err(e) if e.contains("QueueFull")=>1,
            Err(e)=>panic!("{i} {msg:?} {e}"),
        };
        assert_eq!(got>>32,code,"{i} {msg:?}");
        if code==0 {assert_eq!(got as u32,u32::from_le_bytes(msg[1..].try_into().unwrap()))}
        totals[3]+=1;
    }
    println!("{totals:?}");
}
