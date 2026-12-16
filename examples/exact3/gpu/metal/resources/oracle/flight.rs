#![allow(dead_code, unused_imports)]
mod k { include!("abi/gm_resource_flight.rs"); }
enum Command { DrawIndexedIndirect(u32, u64), Other }
// COUNT
// BOUNDARY
fn main() {
    if std::env::args().len()==1 {
        for draws in [0usize,1,2,u32::MAX as usize,1<<32,usize::MAX/20,usize::MAX/20+1] {
            for cap in [0usize,40,usize::MAX] {
                for bypass in [true,false] {
                    let (status,op,bytes,base,next,token)=if draws==0 || bypass {(0,0,0,0,0,0)}
                    else if let Some(n)=draws.checked_mul(20) {
                        match 20usize.checked_add(n) {
                            Some(end) if end<=cap => (1,1794,n,20,end,1),
                            _ => (1,1793,n,0,n,2)
                        }
                    } else {(3,0,0,0,0,0)};
                    println!("gm_flight_case(draws: {draws},commands: {},cap: {cap},bypass: {bypass},status: {status},op: {op},bytes: {bytes},base: {base},next: {next},token: {token})",draws+1);
                }
            }
        }
        return;
    }
    std::panic::set_hook(Box::new(|_|{}));
    let n=std::hint::black_box(usize::MAX);
    let result=std::panic::catch_unwind(||n.next_multiple_of(4096));
    let boundary=std::panic::catch_unwind(overflow_boundary);
    std::panic::set_hook(std::panic::take_hook());
    assert_eq!(result.is_err(),boundary.is_err());
    assert_eq!(boundary.is_err(),std::env::args().nth(1).unwrap()=="checked");
    let mut cache=Default::default();
    let mut lengths=[8192,4096,0,2];
    let mut needed=[17];
    let code=k::gm_flight_acquire(&mut cache,&mut lengths,n as u64,false,&mut needed).unwrap();
    assert_eq!(code,5);
    assert_eq!(lengths,[8192,4096,0,2]);
    if let Ok(v)=result {
        assert_eq!(k::gm_flight_acquire(&mut cache,&mut lengths,n as u64,true,&mut needed).unwrap(),0);
        assert_eq!(needed[0],v as u64);
        assert_eq!(lengths,[4096,0,0,1]);
    }
    let mut state=0x131c40dea8ce91u64;
    let mut total=0;
    let mut tags=[0;257];
    for i in 0..1_000_000 {
        let n=i%258;
        let mut commands=Vec::with_capacity(n);
        for t in &mut tags[..n] {
            state ^= state<<13;
            state ^= state>>7;
            state ^= state<<17;
            *t=state as u8;
            commands.push(if *t==22 { Command::DrawIndexedIndirect(0,0) } else {Command::Other});
        }
        let mut scan=k::GmResourceScan::default();
        for chunk in tags[..n].chunks(256) {
            k::gm_flight_scan(&mut scan,chunk).unwrap();
        }
        assert_eq!(scan.draws,count_indexed_indirect(&commands) as u64,"trial {i} {:?}",&tags[..n]);
        assert_eq!(scan.commands,n as u64);
        total+=1;
    }
    println!("{{\"command_windows_{}\":{total}}}",std::env::args().nth(1).unwrap());
}
