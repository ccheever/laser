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
        let spans:Vec<_>=plan.actions.iter().map(|a|k::WebMutationCode{kind:0,id:0,offset:a.body.offset,length:a.body.len}).collect();
        let names=b"sourceotherothersource";
        let ends=[6,11,16,22];
        let len=if enabled{4}else{3};
        let status=k::web_mutation_actions(&plan.code,&spans,&writes,&names[..ends[len-1] as usize],&ends[..len],3,&mut error).unwrap();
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
