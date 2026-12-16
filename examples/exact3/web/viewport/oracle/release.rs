// Compare both arrays, including counts left after releasing a chain.
// Each span is one occurrence in Plan::each_code, including duplicates.
mod k {include!("viewport.rs");}
use exact_plan::Opcode;

fn main(){
    let mode=std::env::args().nth(1).unwrap_or_default();
    let mut seed=1879u64;
    let mut code=Vec::with_capacity(256);
    let mut selected=0usize;
    let mut cases=0;
    for case in 0..1_000_000 {
        code.clear();
        let mut ready=[0u8;6];
        let mut spans=[0u64;10];
        for (id,span) in spans.iter_mut().enumerate(){
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            if id<6 { ready[id]=(seed>>63) as u8; }
            if id>=6 && seed%7==0 {*span=(code.len() as u64)<<32;continue}
            let start=code.len();
            for j in 0..(seed>>13)%5 {
                let op=seed.rotate_left((10*j) as u32);
                match op%9 {
                    0=>code.push(Opcode::Pop as u8),
                    1=>code.push(255),
                    2=>code.extend([Opcode::LoadResource as u8,0,0,0,0]),
                    _=>code.extend([Opcode::LoadDerive as u8,((op>>28)%6) as u8,0,0,0])
                }
            }
            if code.len()>start && seed%13==0 {code.pop();}
            *span=((start as u64)<<32)|(code.len()-start) as u64;
        }
        if case%3==0 {spans[9]=spans[case%6];}
        let references=|span:u64|{
            let start=(span>>32) as usize;
            let data=&code[start..start+(span as u32 as usize)];
            exact_plan::bytecode::instructions(data).flatten()
                .filter(|i|i.op==Opcode::LoadDerive).map(|i|i.args[0] as usize)
        };
        let mut expected=[0u64;6];
        for span in spans {for id in references(span){expected[id]+=1;}}
        let mut mask=[0u8;6];
        for id in (0..6).rev(){
            if ready[id]==0 || expected[id]!=0 {continue}
            for called in references(spans[id]){expected[called]-=1;}
            mask[id]=1;
            selected+=1;
        }
        let mut uses=[u64::MAX;6];
        let mut bake=[2u8;6];
        if mode!="skip" {
            let rc=k::web_viewport_bake_plan(&code,&spans,&spans[..6],&ready,&mut uses,&mut bake).unwrap();
            assert_eq!(rc,0,"status case {case}");
            if !mode.is_empty(){bake[0]^=1;}
            if mode=="substitute" {bake=mask;}
        }
        if matches!(mode.as_str(),"mark"|"substitute"){mask[0]^=1;}
        assert_eq!(bake,mask,"release case {case}");
        assert_eq!(uses,expected,"counts case {case}");
        cases+=1;
        if mode=="mark" {break;}
    }
    println!("{cases} {selected}");
}
