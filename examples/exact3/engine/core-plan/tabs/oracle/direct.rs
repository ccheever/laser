mod abi { include!("abi/tabs.rs"); }
include!("direct_body.rs");

fn main() {
    let mut seed=0x942fa807u32;
    let mut n=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut code=[0;9];
        let load=if i%2==0 {Opcode::Str} else {Opcode::LoadDerive};
        code[0]=if i%5==0 {(i/5) as u8} else {load as u8};
        code[1..5].copy_from_slice(&seed.to_le_bytes());
        code[5]=if i%3==0 {(i/3) as u8} else {Opcode::Return as u8};
        let code=&code[..if i%7==0 {(i/7)%10} else {6}];
        let want=direct(code,load).map_or(0,|id|(1<<32)+u64::from(id));
        assert_eq!(abi::cp_tabs_direct(code,load as u8).unwrap(),want,"{code:?}");
        n+=1;
    }
    println!("{n}");
}
