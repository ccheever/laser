                let present=value.is_some();
                let next=|phase,reply| port::native::ffi::cp_session_publish_step(
                    index as u64,links.property_mask,forms.is_some(),links.theme.is_some(),
                    present,!reads.is_empty(),phase,reply).unwrap();
                let call=next(0,0);
                let view=(call>>32) as u32;
                let mut phase=call as u32;
                let mut output=value;
                let mut error=None;
                loop {
                    match phase {
                        0=>break,
                        1=>error=forms.as_ref().unwrap().publish(
                            SELECT,binding,p,session.styles.as_ref().and_then(|s|s.paint()),
                            turn,site,field,output.as_ref(),&mut journal,view,
                        ).err(),
                        2=>output=Some((links.theme.unwrap().themed)(p,field,output.take().unwrap())),
                        3=>error=crate::field::publish::<SELECT>(
                            links.selected_columns::<SELECT>(),field,turn,&mut mounted.names,
                            site,output.as_ref(),Some(&mut journal),
                        ).err(),
                        4|5=>{
                            let target=match phase {
                                4=>Destination::Property(site,field,binding),
                                _=>Destination::Style(site,field,forms.unwrap(),view,binding),
                            };
                            state.graph.subscribe(Binding{target,body,reads});
                            break;
                        }
                        7=>return Err(error.unwrap()),
                        _=>panic!("invalid publish request {phase}"),
                    }
                    let reply=match error.as_ref() {
                        None=>0,
                        Some(CoreFault::MalformedStyle)=>1,
                        Some(_)=>2,
                    };
                    phase=next(phase,reply) as u32;
                }
