            let columns=links.selected_columns::<SELECT>();
            let next=|phase,reply| port::native::ffi::cp_session_fieldboot_step(
                SELECT,DATA,p.surface=="terminal",crate::theme::contextual(links),
                columns.is_some(),p.node(id).node_type==crate::vocab::NodeType::TextInput as u8,
                phase,reply).unwrap();
            let mut phase=next(0,0);
            let mut rule:Option<crate::support::Lower>=None;
            let mut selected=None;
            loop {
                let reply=match phase {
                    0|7=>break,
                    1..=3=>{
                        rule=match phase {
                            1=>crate::rule_of(&b,columns),
                            2=>crate::terminal::lookup(&crate::binding_name(&b)),
                            _=>crate::theme::lookup_extra::<SELECT>(links,&crate::binding_name(&b)),
                        };
                        match rule {
                            None=>0,
                            Some(crate::support::Lower::ControlType)=>2,
                            Some(_)=>1,
                        }
                    }
                    4|5=>{
                        selected=match phase {
                            4=>rule.unwrap().field(b.written),
                            _=>crate::theme::dynamic_control_field(p,&b),
                        };
                        match selected {None=>0,Some(Field::HostStyle(_))=>2,Some(_)=>1}
                    }
                    6=>u32::from(crate::literal_value(p,&b).is_some()),
                    _=>panic!("invalid rule request {phase}"),
                };
                phase=next(phase,reply);
            }
            if phase==0 {continue;}
            let field=selected.unwrap();
            let mut error=None;
            let mut body=None;
            let mut image=Image::<DATA>::new(&state,&changes);
            let mut value=None;
            let mut forms=None;
            loop {
                match phase {
                    7=>match lower(p.code(b.expr)) {
                        Ok(steps)=>body=Some(steps),
                        Err(e)=>error=Some(e),
                    },
                    8=>append::lengths(p,p.code(b.expr),body.as_mut().unwrap(),image.deriving),
                    9=>{
                        image.questions=Some(&questions);
                        match port::initial(field,evaluator(body.as_ref().unwrap(),p,&mut image),false) {
                            Ok((v,_))=>value=v,
                            Err(e)=>error=Some(format!("binding {}: {e:?}",index.0)),
                        }
                    }
                    10=>journal.append(&mut image.journal),
                    11=>match port::StyleProvider::prepare(SELECT,index,field,links.styles,p,&b) {
                        Ok(f)=>forms=f,
                        Err(e)=>error=Some(e),
                    },
                    12=>{
                        bindings.push((field,value,body.unwrap(),image.reads.finish(),forms,index));
                        break;
                    }
                    13=>return Err(error.unwrap()),
                    _=>panic!("invalid binding request {phase}"),
                }
                phase=next(phase,u32::from(error.is_some()));
            }
