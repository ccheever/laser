use super::k;
use exact_plan::Opcode;
type Checked<T>=Result<T,String>;
struct Plan {
    facts:Facts, code:Vec<u8>, actions:Vec<Action>, mutations:Vec<Mutation>,
}
struct Facts {app_module:Module}
struct Module {enabled:bool}
struct Action {body:exact_plan::Code}
struct Mutation {slot:exact_plan::SlotsId}
impl Module {
    fn enabled(&self)->bool{self.enabled}
    fn has_source(&self,s:&str)->bool{s=="source"}
}
impl Plan {
    fn code(&self,c:exact_plan::Code)->&[u8]{&self.code[c.offset as usize..(c.offset+c.len) as usize]}
    fn str(&self,id:exact_plan::StrId)->&str{if id.0==0 {"source"}else{"other"}}
}

// The test driver inserts mutation_host::mutation_sends from the pinned tree.
INSERT_MUTATION_SENDS

#[test]
fn generated_actions(){
    let mut state=0x8554e03fu32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state^(state>>15)};
    let mut passed=0;
    let mut malformed=0;
    let mut mixed=0;
    let mut error=[0;64];
    for i in 0..1_000_000 {
        let mut code=vec![0xff];
        let mut actions=Vec::new();
        for j in 0..(next()%3+1) {
            let offset=code.len() as u32;
            if i&1!=0 {code.extend_from_slice(&[34,(next()%3) as u8,0,0,0]);}
            if i&2!=0 {code.extend_from_slice(&[41,0,0,0,0,(next()%3) as u8,0,0,0,0,0]);}
            if j==0 && i&4!=0 {
                // Include every opcode, truncated operands, invalid tags and trailing code.
                code.push((i>>3) as u8);
                for _ in 0..next()%20 {code.push((next()%256) as u8);}
            }
            if j==1 && i&8!=0 {code.push(255);}
            actions.push(Action{body:exact_plan::Code{offset,len:code.len() as u32-offset}});
        }
        let enabled=i&16!=0;
        let writes=[k::WebMutationWrite{slot:0,queued:0,follows:0}];
        let plan=Plan{facts:Facts{app_module:Module{enabled}},code,actions,
            mutations:vec![Mutation{slot:exact_plan::SlotsId(0)}]};
        let rows:Vec<_>=plan.actions.iter().flat_map(|a|[0,0,0,a.body.offset,a.body.len]).collect();
        let ends=[6];
        let status=k::web_mutation_actions(&plan.code,&rows,&writes,&[0,6,6,5,6,5],b"sourceother",
            if enabled {b"source"}else{b""},&ends[..enabled as usize],&mut error).unwrap();
        let got=if status<=-100 {
            malformed+=1;
            Err(String::from_utf8(error[..(-100-status) as usize].to_vec()).unwrap())
        }else if status<0{
            mixed+=1;
            let size=k::web_mutation_error(status,&mut [0;256]).unwrap();
            let mut msg=vec![0;size as usize];
            assert_eq!(k::web_mutation_error(status,&mut msg).unwrap(),size);
            Err(String::from_utf8(msg).unwrap())
        }else{
            passed+=1;
            Ok((status&1!=0,status&2!=0))
        };
        assert_eq!(mutation_sends(&plan),got,"case {i} {:?}",plan.code);
    }
    println!("mutation_actions {passed} {malformed} {mixed}");
}

// Every role refers to the same code. All derive and resource indices
// point back to that code. Rust's active::visit sees one unique span.
#[test]
fn generated_gate_walk(){
    use exact_plan::{Operand,bytecode::instructions};
    let mut valid=0;
    let mut invalid=0;
    let mut state=0x97acb26bu32;
    for i in 0..1_000_000u32 {
        state=state.wrapping_mul(1103515245).wrapping_add(12345);
        let mut input=[0u8;32];
        input[0]=i as u8;
        let mut iter=instructions(&input);
        let _=iter.next();
        let width=iter.next().map_or(1,|x|x.map_or_else(|e|e.pc,|op|op.pc));
        let len=if state%4==0 && width>1 {1+state as usize%(width-1)}else{width};
        let query=(i>>8)%3;
        let code=&input[..len];
        let rows=[0,2,4,6].map(|kind|k::WebMutationCode{kind,id:0,offset:0,length:len as u32});
        let got=k::web_mutation_walk(code,&rows,query,(state&1) as u8,0).unwrap();
        let want=if let Ok(op)=instructions(code).next().unwrap() {
            valid+=1;
            (match query {
                0=>matches!(op.op,Opcode::Add|Opcode::Sub|Opcode::Mul|Opcode::Div|Opcode::Rem),
                1=>op.op.operands().contains(&Operand::Idx("resources")),
                _=>!matches!(op.op,Opcode::LoadSlot|Opcode::StoreSlot)
            }) as i64
        }else{invalid+=1;-3};
        assert_eq!(got,want,"case {i} query {query} {code:?}");
        // Reach the same singleton through an ordinary handler and a
        // resource argument, or through the region owner's routed roots.
        let none=u32::MAX;
        let nodes=[0,none,none,0,0,0,0,1];
        let handlers=[0,0,0,1];
        let actions=[0,0,0,0,len as u32];
        let routed=(state&1) as u8;
        let packed=[len as u64];
        let resource=[0,0,1,0,0,0,0];
        let mut scratch=[0;4];
        let selected=k::web_mutation_view_walk(code,&rows[1..2],query,routed,0,
            &nodes,&[],&[],&[],&handlers,&actions,&[],&[],&[],0,99,&[],&packed,&[0],&[],
            &resource,&packed,&[],&mut scratch).unwrap();
        assert_eq!(selected,want,"shared view {i} query {query} {code:?}");
    }
    println!("mutation_walk {valid} {invalid}");
}
