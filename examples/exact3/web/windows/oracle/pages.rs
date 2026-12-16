// Exercise the K page-key reader with the pinned core-regions library.
include!(env!("BINDINGS"));
use exact_core_regions::template::delivered::own;

fn main() {
    let mut state=0xd06e83d3u32;
    let mut random=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>16};
    let mut accepted=0;
    let mut cases=0;
    let mut literals=0;
    let mut plan=exact_plan::builder::PlanBuilder::new(0,1);
    let ty=plan.primitive(exact_plan::TypeKind::Number);
    let number=plan.constant(&exact_plan::Value::Number(-0.));
    let alias=plan.derive("number",ty,number);
    plan.set_derive_unsettled(alias,None);
    let plan=plan.finish().unwrap();
    let derives:Vec<_>=plan.derives.iter().flat_map(|d|[
        d.body.offset,d.body.len,d.owner.map_or(u32::MAX,|id|id.0),d.unsettled as u32,d.ty.0
    ]).collect();
    for i in 0..1_000_000 {
        let mut body=Vec::new();
        for _ in 0..random()%8 {
            match random()%7 {
                0=>body.extend([10,(random()%3) as u8,0]),
                1=>body.extend([47,0,0]),
                2=>body.extend([33,random() as u8]),
                3=>body.extend([2,0,0,0,0]),
                4=>body.extend([1,random() as u8]),
                5=>body.extend([0,0,0,0,0,0,0,0,0]),
                _=>body.push((13+random()%29) as u8),
            }
        }
        if i%3==0{body.push((i%256) as u8);}
        if i%5!=0{body.push(40);}
        if i%9==0 && !body.is_empty(){body.truncate(random() as usize%body.len());}
        if i<65536 {
            let mut pool=plan.code.to_vec();
            let at=pool.len() as u32;
            let input=match i%9 {
                0=>&[7,0,0,0,0,40][..],
                1=>&[7,1,0,0,0,40],
                2=>&[1,1,40],
                _=>body.as_slice()
            };
            pool.extend_from_slice(input);
            let mut row=[0;7];
            let site=[4,u32::MAX,u32::MAX,0,0,1,0,0];
            assert_eq!(ffi::web_window_view_node(&site,&[0,37,at,input.len() as u32,1],&[],&derives,
                &[37;6],&pool,&[],0,&mut row).unwrap(),1);
            assert_eq!(row[4]==0,exact_plan::bytecode::is_literal(&plan,input),"literal {i}: {input:?}");
            literals+=1;
        }
        let expected=own(&body);
        let mask=ffi::web_window_lazy_policy(1,0,0,&[],&[0],&[],&[0],true,&body,&[0;4],32768).unwrap();
        assert_eq!(mask,if expected{7}else{0},"trial {i}, bytes {body:?}");
        accepted+=usize::from(expected);
        cases+=1;
    }
    println!("{cases} {accepted} {literals} {}",scope::compare());
}

// The traversal and ordered-set membership come from web/src/active.rs.
// Expose one derive and one resource input, including cyclic references.
mod scope {
    use std::collections::BTreeSet;
    use exact_plan::{Code,Opcode};
    struct Derive {body:Code}
    struct Plan {
        pool:Vec<u8>,
        derives:[Derive;1],
        resources:[Code;1],
    }
    impl Plan {
        fn code(&self,c:Code)->&[u8]{&self.pool[c.offset as usize..][..c.len as usize]}
    }
    fn resource_inputs(_: &Plan,input:&Code)->[Code;1]{[*input]}
    include!(env!("VISIT"));
    pub fn compare()->usize {
        let mut trials=0;
        let mut seed=371u32;
        let mut pick=|limit| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed>>8)%limit
        };
        let mut plan=Plan{pool:vec![],derives:[Derive{body:Code::default()}],resources:[Code::default()]};
        let pack=|c:Code|u64::from(c.offset)<<32|u64::from(c.len);
        for _ in 0..1_000_000 {
            plan.pool.clear();
            let mut ranges=[Code::default();3];
            for range in &mut ranges {
                range.offset=plan.pool.len() as u32;
                for _ in 0..pick(6) {
                    match pick(8) {
                        0=>plan.pool.extend([6,0,0,0,0]),
                        1=>plan.pool.extend([7,0,0,0,0]),
                        2=>plan.pool.extend([8,0,0,0,0]),
                        3=>plan.pool.extend([11,1,0]),
                        4=>plan.pool.extend([10,pick(4) as u8,0]),
                        5=>plan.pool.extend([47,pick(4) as u8,0]),
                        _=>plan.pool.extend([1,0]),
                    }
                }
                plan.pool.push(40);
                range.len=plan.pool.len() as u32-range.offset;
            }
            let [root,derived,input]=ranges;
            plan.derives[0].body=derived;
            plan.resources[0]=input;
            let depth=pick(4);
            let captures=[Opcode::LoadSlot,Opcode::LoadResource,Opcode::LoadDerive,Opcode::LoadBound]
                .into_iter().any(|op| !access(&plan,root,op).is_empty());
            let local=[Opcode::LoadItem,Opcode::LoadIndex].into_iter().any(|op|access(&plan,root,op).contains(&depth));
            let flags=super::ffi::web_window_scope(&plan.pool,pack(root),depth,&[pack(derived)],&[pack(input)],&[1],
                &mut [0;32],&mut [0;128]).unwrap();
            assert_eq!(flags,captures as i32 + 2*local as i32,"scope {trials} depth {depth} {:?}",plan.pool);
            trials+=1;
        }
        trials
    }
}
