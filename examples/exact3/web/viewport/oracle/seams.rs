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

fn pointer_cases(skip:&str) -> usize {
    let plan=exact_plan::Plan::default();
    let mut seed=1879u64;
    let mut stack=[0;24];
    let mut ins=[0;96];
    let mut visible=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let bytes=seed.to_le_bytes();
        let mut data=[0;12];
        data[0]=bytes[0]%9;
        data[1..9].copy_from_slice(&bytes);
        data[9]=40;
        let size=match i%5 {
            0=>{data[0]=0;10},
            1=>{data[0]=2;data[5]=40;6},
            2=>{data[0]=1;data[2]=40;3},
            _=>bytes[1] as usize%13
        };
        let literal=exact_plan::bytecode::is_literal(&plan,&data[..size]);
        let answer=if skip=="literal" {0} else {
            k::web_viewport_walk_literal(size as u64,&data,&[],&[],&mut stack,&mut ins).unwrap()
        };
        assert_eq!(answer,literal as i32,"literal case {i}");
        let none=u32::MAX;
        let kind=(bytes[2]%3) as u32;
        let prop=(bytes[3]%4) as u32;
        let marked=bytes[3]>>7;
        let hidden_owner=if bytes[4]<32 {(bytes[4]&1) as u32}else{none};
        let baked=if bytes[4]>195 {(bytes[4]&1) as u32}else{none};
        let choices=bytes[5]%10;
        let nodes=[kind,none,0,0,0,1,0,0, 1,none,1,1,1,0,0,0];
        let region=[5,none,none,0,0,size as u32,0,0,0,2];
        let mut hidden=[0;2];
        let mut mount=[0];
        if skip!="visibility" {
            assert_eq!(k::web_viewport_visibility(&nodes,&region,&[0,0],&[0,prop,0,size as u32,1],
                &[baked],&[0,1,3,5],&[hidden_owner],&[0,0],&[marked],&[0],&[choices],&data,&[],&[],
                &mut stack,&mut ins,&mut [0;6],&mut [0;6],&mut [0;2],&mut hidden,&mut mount).unwrap(),0);
        }
        let mut masks=[0,0];
        let mut mode=0;
        if choices<8 && hidden_owner==none && (baked==1 || (kind<2 && prop!=3 && (marked!=0 || literal))) {
            visible+=1;
            if baked!=1 {masks[0]=7-choices as u32;}
            if baked!=0 {masks[1]=choices as u32;}
            mode=if baked==0 {1}else{2};
        }
        assert_eq!((mount[0],hidden),(mode,masks),"visibility case {i}");
    }
    visible
}

fn list_cases(skip:&str) -> usize {
    let mut seed=1879u64;
    let mut kept=0;
    let none=u32::MAX;
    let tags=[4,3,5,1];
    let mut stack=[0;32];
    let mut ins=[0;60];
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let bytes=seed.to_le_bytes();
        let kind=(bytes[0]%5) as u32;
        let each=bytes[1]&1;
        let pitch=[bytes[2]&1,bytes[3]&1];
        let platforms=bytes[4]&1!=0;
        let nodes=[4,none,none,0,0,0,0,0, kind,none,0,0,0,1,0,0];
        let regions=[0,0,none,0,0,0,0,0,0,1, each as u32,1,none,1,0,5,5,5,1,0];
        let mode=if i%2==0 {none}else{1};
        let contains=match kind {4=>pitch[1]!=0,3=>false,_=>pitch[0]!=0};
        let expected=platforms && each==1 && !contains;
        let result=if skip=="lists" {0} else {
            k::web_viewport_lists(&nodes,&regions,&[0],&tags,&pitch,platforms,mode,&mut [0;2],&mut [0;2]).unwrap()
        };
        assert_eq!(result,expected as i32,"lists case {i}");
        kept+=expected as usize;
        let prop=(bytes[5]%6) as u32;
        let result=if skip=="containment" {0} else {
            k::web_viewport_containment(&nodes,&[0,prop,0,0,0],5,&pitch,&mut [0;2]).unwrap()
        };
        assert_eq!(result,(prop==5 && pitch[1]==0) as i32,"containment case {i}");
        let mut roots=[0;4];
        let pane=bytes[6]&1!=0;
        let size=if skip=="roots" {0} else {
            k::web_viewport_roots(&regions,1,&[((pane as u64)<<32)|1,5],&mut roots).unwrap()
        };
        assert_eq!(size,3+((pane as i64)<<32),"roots case {i}");
        assert_eq!(roots[..3],[5,(5<<32)|5,5]);
        let load=Opcode::LoadSlot as u8;
        let resource=Opcode::LoadResource as u8;
        let derive=Opcode::LoadDerive as u8;
        let id=bytes[7]%3;
        let data=[derive,0,0,0,0,resource,0,0,0,0,load,id,0,0,0,load,2,0,0,0];
        let leaf=bytes[5]&1;
        let paged=bytes[4]&1;
        let n=if skip=="walk" {0} else {
            k::web_viewport_list_walk(&data,&roots[..3],&[(10<<32)|5],&[(15<<32)|5],&[],
                &[9,0,0,0,1,0,0],&[leaf],&mut [0],&mut [0],&mut [0],&mut stack,&mut ins).unwrap()
        };
        // Rust pops the duplicate last child first, follows its derive,
        // then the key's resource gate. The original child is already seen.
        let spans=if leaf==0 {&[0,10,5,15][..]}else{&[0,5,15][..]};
        assert_eq!(n,6*spans.len() as i64,"walk case {i}");
        let mut terms=Vec::new();
        let mut navigate=pane;
        for (j,&start) in spans.iter().enumerate(){
            let op=exact_plan::bytecode::instructions(&data[start..start+5]).next().unwrap().unwrap();
            assert_eq!((ins[6*j+1],ins[6*j+2]),(op.op as u64,op.args[0] as u64));
            match op.op {
                Opcode::LoadDerive if leaf!=0=>terms.push(7u64<<32),
                Opcode::LoadResource=>terms.push((if paged==1 {5u64}else{8u64})<<32),
                Opcode::LoadSlot=>match op.args[0] {
                    0=>navigate=true,
                    1=>terms.push(4u64<<32),
                    _=>terms.push((6u64<<32)|1),
                },
                _=>{}
            }
        }
        let mut out=[0;8];
        let len=if skip=="versions" {0} else {
            k::web_viewport_versions(&ins[..n as usize],1,pane,true,false,&[1,2],&[0,1,0],
                &[leaf],&[paged],&mut [0],&mut out).unwrap()
        };
        assert_eq!(len,terms.len() as i64+((navigate as i64)<<32),"versions case {i}");
        assert_eq!(&out[..terms.len()],terms);
    }
    kept
}
