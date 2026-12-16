// Use the original route_test body, including its instruction decoder.
// Convert the plan once and keep the subject span in sync for each run.
#[test]
fn web_split_generated_subjects() {
    use exact_plan::{Operand,Code};
    fn op(out:&mut Vec<u8>,code:O,arg:u32) {
        out.push(code as u8);
        for (i,kind) in code.operands().iter().enumerate() {
            let width=match kind {
                Operand::U8|Operand::Enum(_)=>1,
                Operand::U16=>2,
                Operand::F64=>8,
                _=>4,
            };
            let value=if i==0 {arg as u64} else {0};
            out.extend_from_slice(&value.to_le_bytes()[..width]);
        }
    }
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/route-loading/stack-routes/app.contract");
    let (mut raw,_)=contract::compile_path_mapped_with_omissions(&path,false).unwrap();
    let (mut v,routes,derives,[router,each,_])=selector_rows(&Plan::new(&raw));
    let start=raw.code.len();
    let mut counts=[0usize;3];
    let mut state=0x938ecc8du32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>8};
    for i in 0..1_000_000 {
        let index=next() as usize%raw.regions.len();
        let name=routes[next() as usize%routes.len()];
        let data=raw.code.to_mut();
        data.truncate(start);
        let seed=i%10==7;
        match i%10 {
            4=>op(data,O::LoadItem,next()%5),
            5=>op(data,O::LoadDerive,next()%(derives.len()/3) as u32),
            _=>{
                let slot=if i%10==1 {1+next()%100} else {router-1};
                op(data,O::LoadSlot,slot);
                op(data,O::Call,if i%10==2 {Stdlib::Stack as u32} else {Stdlib::Top as u32});
            }
        }
        op(data,O::Field,if i%10==3 {2+next()%200} else {1});
        if seed {for _ in 0..next()%9 {op(data,O::Str,name);}}
        op(data,O::Str,name);
        op(data,O::Eq,0);
        op(data,O::Return,0);
        if i%10==6 {data.truncate(start+next() as usize%(data.len()-start));}
        if i%10==8 {data[start]=255;}
        if i%10==9 {data.push(next() as u8);}
        let size=(data.len()-start) as u32;
        let saved=raw.regions[index].subject;
        raw.regions[index].subject=Code{offset:start as u32,len:size};
        v.regions[10*index+4]=start as u32;
        v.regions[10*index+5]=size;
        let mut plan=Plan::new(&raw);
        if seed {
            plan.facts.publication_work=std::rc::Rc::new(crate::census::PublicationWork{
                any_route_test:true,..Default::default()
            });
        }
        let expected=original_route_test(&plan,index).map_or(0,|value|
            1+routes.iter().position(|&id|plan.str(StrId(id))==value).unwrap() as i64);
        let got=split_k::web_split_route_test(&v.nodes,&v.regions,&v.arms,&v.strs,&v.text,&plan.code,
            &routes,&derives,index as u32,router,each,seed as u32).unwrap();
        assert_eq!(got,expected,"selector {i} at region {index}: {:?}",&plan.code[start..]);
        let bad=exact_plan::bytecode::instructions(&plan.code[start..]).any(|i|i.is_err());
        drop(plan);
        raw.regions[index].subject=saved;
        v.regions[10*index+4]=saved.offset;
        v.regions[10*index+5]=saved.len;
        counts[if bad {2} else if got>0 {0} else {1}]+=1;
    }
    assert!(counts.iter().all(|&n|n>0));
    eprintln!("SPLIT-SUBJECTS {counts:?}");
}
