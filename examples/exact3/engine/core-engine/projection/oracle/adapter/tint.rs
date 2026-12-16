                            use exact_core_plan::paint::Tint;
                            let (tag,a,b)=match tint {
                                None=>(0,0,0),
                                Some(Tint::Pair([a,b]))=>(1,a,b),
                                Some(Tint::Role(r))=>(2,r.into(),0),
                                Some(Tint::Current)=>row.layout.map_or((3,0,0),|l|(3,l.color,l.dark)),
                            };
                            let mut result=[0;4];
                            assert!(ce_bindings::ce_projection_tint(img_kind,tag,a,b,row.layout.is_some(),
                                row.layout.is_some_and(|l|l.text.paired_ink()),row.layout.is_some_and(|l|l.text.colour()),
                                &mut result).unwrap());
                            let tint=(result[0]!=0).then_some([result[1],result[2]]);
                            let tint_role=result[3].checked_sub(1).map(|v|v as u8);
