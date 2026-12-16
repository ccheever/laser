#![allow(dead_code)]
mod k {include!("chain_abi/chains.rs");}
mod contract_lower {
    pub use lower::forma_vocab;
    pub mod anatomy {
        pub mod slot {
            use crate::k;
            use lower::anatomy::slot as rust;
            use serde_json::Value;
            use std::collections::HashMap;
            // Preserve the external producer's library input. The conversion
            // dictionary and K-selected ordinals live only for one call.
            pub struct SlotChains(Value);
            impl SlotChains {
                pub fn from_ir(library:&Value)->Self { Self(library.clone()) }
            }
            struct Loans {
                ids:HashMap<String,u32>,
                index:Vec<u32>,
                // One opaque Rust value per chain for the scale and diagnostic provider.
                payloads:Vec<rust::SlotChains>,
            }
            impl Loans {
                fn from_ir(library:&Value)->Self{
                    let input=library.as_array().unwrap();
                    let mut entries=Vec::new();
                    let mut keys=Vec::new();
                    let mut ids=HashMap::new();
                    for entry in input {
                        let first=keys.len();
                        for node in entry["chain"].as_array().into_iter().flatten(){
                            let rows=node["rows"].as_array().into_iter().flatten()
                                .filter(|r|r[0].is_string()).filter_map(|r|r[1].as_str()).map(str::trim);
                            let tokens=node["tokens"].as_array().into_iter().flatten().filter_map(Value::as_str);
                            for name in rows.chain(tokens){
                                let next=ids.len() as u32;
                                keys.push(*ids.entry(name.to_owned()).or_insert(next));
                            }
                        }
                        entries.extend([u32::from(entry["library"]==true),first as u32,(keys.len()-first) as u32]);
                    }
                    let mut ordinals=vec![0;input.len()];
                    let mut index=vec![0;2*keys.len()];
                    let n=k::cl_anatomy_slot_slot_chains_from_ir(&entries,&keys,&mut ordinals,&mut index).unwrap();
                    assert_ne!(n,u64::MAX);
                    index.truncate(n as u32 as usize*2);
                    let payloads=ordinals[..(n>>32) as usize].iter()
                        .map(|&i|rust::SlotChains::from_ir(&Value::Array(vec![input[i as usize].clone()])))
                        .collect();
                    Self{ids,index,payloads}
                }
            }

            pub fn check_slots(folding:&exact_forma::Folding,before:Option<&exact_forma::Folding>,
                               chains:&SlotChains,touched:&[&str])->Vec<exact_forma::Diagnostic>{
                let chains=Loans::from_ir(&chains.0);
                let mut ids:HashMap<&str,u32>=chains.ids.iter().map(|(s,&i)|(s.as_str(),i)).collect();
                let mut intern=|s|{let i=ids.len() as u32; *ids.entry(s).or_insert(i)};
                let mut tokens=vec![];
                let mut edges=vec![];
                for t in &folding.tokens{
                    tokens.extend([intern(&t.name),edges.len() as u32,(t.names.len()+t.bases.len()) as u32]);
                    edges.extend(t.names.iter().chain(&t.bases).map(|s|intern(s)));
                }
                let changed=touched.iter().map(|&s|intern(s)).collect::<Vec<_>>();
                let mut todo=vec![0;ids.len()];
                let mut reached=vec![0;ids.len()];
                let mut selected=vec![0;chains.payloads.len()];
                assert_eq!(k::cl_anatomy_slot_check_slots(&tokens,&edges,&chains.index,&changed,
                    &mut todo,&mut reached,&mut selected).unwrap(),0);
                let mut out=vec![];
                for (chain,flag) in chains.payloads.iter().zip(selected){
                    if flag==1 {out.extend(rust::check_slots(folding,before,chain,&[]));}
                }
                out
            }
        }
    }
}

include!("direct_slots/contract/cli/tests/it/forma_serve_slots.rs");

#[test]
fn selected_refusals(){
    use contract_lower::anatomy::slot as adapter;
    use lower::anatomy::slot as reference;
    let dir=app("differential",DESIGN);
    let app=contract::forma_params::params_of(&dir.join("app.contract"));
    let (folding,_)=contract::forma_params::fold_with(DESIGN,&app,&lower::forma_vocab(),None).unwrap();
    let library=serde_json::json!([
        {"name":"Closed","chain":[]},
        {"library":true,"name":"First","chain":[{"tag":"column","rows":[["width","0"]],"tokens":["lib.w","lib.w"]}]},
        {"library":true,"name":"Second","chain":[{"tag":"column","rows":[["opacity","0"]],"tokens":["lib.op"]}]}
    ]);
    let stock=reference::SlotChains::from_ir(&library);
    let staged=adapter::SlotChains::from_ir(&library);
    let mut lengths=Vec::new();
    for touched in [&[][..],&["lib.w"],&["space.md"],&["lib.op"],&["lib.op","lib.w"],&["missing"]]{
        let want=reference::check_slots(&folding,None,&stock,touched);
        let got=adapter::check_slots(&folding,None,&staged,touched);
        assert_eq!(got,want,"{touched:?}");
        lengths.push(got.len());
    }
    assert_eq!(lengths,[2,1,1,1,2,0]);
    std::fs::remove_dir_all(dir).unwrap();
}
