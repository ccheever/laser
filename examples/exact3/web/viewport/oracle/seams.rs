// Draw action bodies from the pinned plan grammar. Rust stops the stream
// at the first malformed instruction and retains every earlier Refresh.
fn action_cases(skip:&str) -> usize {
    let mut seed=1879u64;
    let mut matches=0;
    let mut code=Vec::new();
    let mut rows=[0;14];
    assert_eq!(Opcode::Refresh as u8,42);
    assert_eq!(Opcode::Pop as u8,36);
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let id=(seed>>32) as u8&1;
        let flags=[1-id,id];
        code.clear();
        code.push(255);
        match i%8 {
            0=>code.push(Opcode::Pop as u8),
            1=>code.extend([Opcode::LoadDerive as u8,0,0,0,0]),
            2=>code.extend([Opcode::LoadResource as u8,1,0,0,0]),
            3=>code.extend([Opcode::Refresh as u8,id,0,0,0,255]),
            4=>code.push(255),
            5=>code.extend([Opcode::Refresh as u8,1-id,0,0,0]),
            6=>code.extend([Opcode::Refresh as u8,id,0,0,0]),
            _=>code.extend([Opcode::Pop as u8,Opcode::Pop as u8]),
        }
        if i%2==0 {code.extend([Opcode::Refresh as u8,id,0,0,0]);}
        if i%7==0 {code.truncate(1+((seed>>16) as usize%code.len()));}
        if i==1 {code.resize(65537,Opcode::Pop as u8);}
        let body=&code[1..];
        let refresh=exact_plan::bytecode::instructions(body).flatten().any(|ins|
            ins.op==Opcode::Refresh && flags[ins.args[0] as usize]!=0);
        let actions=[0,0,0,1,body.len() as u32];
        let gate=seed%17==0;
        rows[id as usize*7+4]=gate as u32;
        rows[(1-id) as usize*7+4]=0;
        let action=[0u32];
        let handlers=[0;4];
        let mutations=[u32::MAX,0];
        let explicit=[id as u32];
        let has_refresh=seed%31==0;
        let expected=gate || has_refresh || (i%5!=4 && refresh);
        let got=if skip=="gate" {0} else {k::web_viewport_gated_view(&code,&flags,&rows,
            if i%5==0 {&handlers}else{&[]},&actions,if i%5==1 {&action}else{&[]},
            if i%5==2 || i%5==3 {&mutations}else{&[]},if has_refresh {&explicit}else{&[]}).unwrap()};
        assert_eq!(got,expected as i32,"gate case {i}");
        matches+=expected as usize;
        let args=[seed,!seed,seed.rotate_left(7)];
        let mut dst=[0;3];
        let n=i%4;
        let count=if skip=="arguments" {0} else {k::web_viewport_gate_codes(3-n,n,&args,&mut dst).unwrap()};
        assert_eq!(count,n as i64,"arguments case {i}");
        assert_eq!(dst[..n as usize],args[3-n as usize..]);
    }
    matches
}
