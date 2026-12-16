
// Only in a private test module of the unmodified Rust dataset owner.
// Supply the same single literal pair to lower, the field collector and
// NativeProps. The assembler supplies the wire encoding and string ids.
#[cfg(test)]
pub(super) fn compare_paint(plan:&Plan,mut x:u64,limit:usize)->[usize;2] {
    let mut compared=[0;2];
    use exact_plan::{asm::Asm,builder::PlanBuilder};
    use expr_k as k;
    let mut builder=PlanBuilder::new(0,1);
    let mut asm=Asm::new();
    asm.str(builder.str("key"));
    asm.str(builder.str("value"));
    asm.native_props(1);
    let code=builder.code(asm);
    let owner=builder.finish().unwrap();
    let wire=owner.code(code);
    let mut dst=vec![0;2048];
    let mut css=vec![0;8192];
    let mut spans=[0;8];
    let mut meta=[0;4];
    let mut packed=vec![0;2048];
    let mut tmp=vec![0;2048];
    let mut fields=Vec::new();
    let mut facts=Vec::new();
    fn append(buf:&mut Vec<u8>,text:&str){
        buf.extend_from_slice(&(text.len() as u32).to_le_bytes());
        buf.extend_from_slice(text.as_bytes());
    }
    for index in 0..limit {
        x^=x<<13;
        x^=x>>7;
        x^=x<<17;
        let pick=(x as usize)%18;
        let (key,property)=if pick<13 {
            let (_,key,prop)=contract_lower::dataset::PAINT_PARTS[pick];
            (key,prop)
        }else{
            (["demo","exact-selection-color","x","bad-key-1","exact-gesture"][pick-13],"plain")
        };
        let n=(x>>14) as u16;
        let mut value=match property {
            "box-shadow"=>match (x>>32)%3 {
                0=>format!("0 0 {}px #{:06x}",n%99,x&0xffffff),
                1=>format!("none, {n}"),
                _=>format!("{n}px 0 #123456"),
            },
            "transition"=>format!("box-shadow {n}ms {}",["ease","linear","invalid","ease-in"][(x>>48)as usize%4]),
            "background-color"=>format!("#{:06X}",x&0xffffff),
            "backdrop-filter"=>format!("blur({}.{}px)",n%80,x%10),
            "plain"=>format!("🙂{}\\<\\\"\u{2028}",x),
            _=>format!("{n}{}",["px","","px ","0"][(x>>48)as usize%4]),
        };
        match (x>>40)%16 {
            0=>value.clear(),
            1=>value.push('\0'),
            2=>value.push('>'),
            3=>value.push('é'),
            4=>value.push_str("ff"),
            _=>(),
        }
        fields.clear();
        facts.clear();
        for s in [key,"0",&value] {append(&mut fields,s);}
        for s in [key,&value,"",""] {append(&mut facts,s);}
        plan.facts.part_rules.borrow_mut().clear();
        let pairs=vec![known(Value::str(key)).unwrap(),known(Value::str(&value)).unwrap()];
        let expected=lower(plan,pairs).map(|e|e.js);
        let rules=plan.facts.part_rules.borrow();
        for program in [false,true] {
            let size=if program {
                k::web_dataset_program(wire,&facts,&[],0,0,&[0],&mut tmp,&mut packed,&mut css,&mut spans,&mut meta,&mut dst).unwrap()
            } else {
                k::web_dataset_collect(&fields,&[0],&mut css,&mut spans,&mut meta,&mut dst).unwrap()
            };
            let actual=if size>=0 {
                Ok(&dst[..size as usize])
            }else{
                let len=if size == -10 {
                    k::web_edits_invalid(meta[3],&mut dst).unwrap()
                }else{
                    k::web_dataset_error(false,size,key.as_bytes(),&mut dst).unwrap()
                };
                assert!(len>=0,"{index} {program} {key} {value:?} {size} {len}");
                Err(&dst[..len as usize])
            };
            assert_eq!(actual,expected.as_ref().map(|s|s.as_bytes()).map_err(|s|s.as_bytes()),"{index} {program} {key} {value:?}");
            assert_eq!(meta[2] as usize,rules.len(),"{index} {program} {key} {value:?}");
            for (rule,pair) in rules.iter().zip(spans.chunks_exact(2)) {
                let p=pair[0]as usize;
                assert_eq!(&css[p..p+pair[1]as usize],rule.as_bytes(),"{index} {program} {key} {value:?}");
            }
            compared[usize::from(program)]+=1;
        }
    }
    plan.facts.part_rules.borrow_mut().clear();
    compared
}

#[cfg(test)]
pub(super) fn compare_folded_width() {
    use exact_plan::{asm::Asm,builder::PlanBuilder};
    use expr_k as k;
    for word in ["A", "é", "🙂", "𐐀a"] {
        let mut builder=PlanBuilder::new(0,1);
        let mut asm=Asm::new();
        let key="exact-slider-thumb-size";
        asm.str(builder.str(key));
        asm.str(builder.str(word));
        asm.call(Stdlib::Length);
        asm.native_props(1);
        let code=builder.code(asm);
        let compiled=builder.finish().unwrap();
        let plan=Plan::new(&compiled);
        let scope=super::Scope{authored_data:Scope::Live,..Default::default()};
        let result=lower_checked(&plan,code,&scope,None,&mut false,None).unwrap();
        let rules=plan.facts.part_rules.borrow();
        assert_eq!(rules.len(),2);
        let mut facts=vec![];
        for s in [key,word] {
            facts.extend_from_slice(&(s.len() as u32).to_le_bytes());
            facts.extend_from_slice(s.as_bytes());
        }
        let mut css=[0;4096];
        let mut spans=[0;8];
        let mut meta=[0;4];
        let mut dst=[0;256];
        let size=k::web_dataset_program(plan.code(code),&facts,&[],0,0,&[0],&mut [0;512],
            &mut [0;512],&mut css,&mut spans,&mut meta,&mut dst).unwrap();
        assert_eq!(size,result.js.len() as i64,"{word:?}");
        assert_eq!(&dst[..size as usize],result.js.as_bytes(),"{word:?}");
        assert_eq!(meta[2] as usize,rules.len());
        for (rule,pair) in rules.iter().zip(spans.chunks_exact(2)) {
            let base=pair[0] as usize;
            assert_eq!(&css[base..base+pair[1] as usize],rule.as_bytes(),"{word:?}");
        }
    }
}
