include!(concat!(env!("S"),"/rd/reader.rs"));
use std::{hint::black_box,time::Instant};
use exact_store_reader::{read, Outcome};
use std::collections::BTreeMap;
fn measure(k:bool,dir:&BTreeMap<u32,Vec<u8>>)->(u128,usize){
    let start=Instant::now();
    let mut sum=0;
    for _ in 0..50000{
        let id=black_box(0);
        if k{
            let mut out=[0u8;36];
            let tag=sr_read(&dir[&id],&[id,184],&mut out).unwrap();
            assert_eq!(tag,1);
            sum+=black_box(u32::from_le_bytes(out[16..20].try_into().unwrap()) as usize);
        }else{
            let Outcome::Store(s)=read(black_box(dir)) else{panic!()};
            sum+=black_box(s.reserved.unwrap() as usize);
        }
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    let mut slot=b"ExBS\r\n\x1a\0\x01\0\x01\0".to_vec();
    let crc=|b:&[u8]|!b.iter().fold(!0u32,|a,&x|(0..8).fold(a^x as u32,|v,_|(v>>1)^if v&1==1{0x82f63b78}else{0}));
    slot.extend(crc(&slot).to_le_bytes());
    slot.extend(1u64.to_le_bytes());
    slot.extend(0u64.to_le_bytes());
    slot.extend(3u32.to_le_bytes());
    slot.resize(44,0);
    slot.extend(1u64.to_le_bytes());
    slot.extend(crc(&slot).to_le_bytes());
    slot.resize(184,0);
    let dir=BTreeMap::from([(0,slot)]);
    println!("50000 single reservation reads, Rust ns, K ns, checksum");
    for i in 0..5{
        let mut v=[(0,0);2];
        for j in 0..2{let k=(i+j)%2;v[k]=measure(k==1,&dir);}
        assert_eq!(v[0].1,v[1].1);
        println!("{},{},{}",v[0].0,v[1].0,v[0].1);
    }
}
