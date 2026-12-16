#[path="abi/p3bank.rs"] mod bank;
include!("replay.rs");

fn main(){
    let mut hits=0;
    for bytes in std::fs::read_to_string("tables.txt").unwrap().lines() {
        let d=bytes.as_bytes().chunks_exact(2).map(|v|u8::from_str_radix(std::str::from_utf8(v).unwrap(),16).unwrap()).collect::<Vec<_>>();
        let word=|i:usize|u32::from_le_bytes(d[4*i..4*i+4].try_into().unwrap());
        let bytes=&d[24..24+word(5) as usize];
        let mut store=[0u32;8192];
        let r=k::p3_shapes_decode(bytes,0,&mut [0;512],&mut store,&mut [0;1024]).unwrap();
        assert_eq!(r.code,word(1));
        if r.code!=0 {continue}
        let mut copy=[0u32;8192];
        round_trip(&store,&mut copy);
        let mut out=vec![0;bytes.len()];
        let end=k::p3_shapes_encode(&copy,&mut out,0).unwrap() as usize;
        assert_eq!(end,word(4) as usize);
        assert_eq!(&out[..end],&bytes[..end]);
        hits+=1;
    }
    assert!(hits>0);
    for (n,m,answer) in [(0,64,64),(32,64,64),(33,64,66),(0x7fffffff,1,0xfffffffe),(0x80000000,1,u32::MAX),(u32::MAX,1,u32::MAX)]{
        assert_eq!(bank::p3_bank_grow(n,m).unwrap(),answer);
    }
    assert_eq!(bank::p3_bank_scale(0,0),Err(bank::LaserError::ContractViolation));
    for stride in [1u32,2,3,4,8] {
        let end=u32::MAX/stride;
        for n in [0,1,end-1,end,end.saturating_add(1),u32::MAX] {
            assert_eq!(bank::p3_bank_scale(n,stride).unwrap(),n.saturating_mul(stride));
        }
    }
    println!("{hits}");
}
