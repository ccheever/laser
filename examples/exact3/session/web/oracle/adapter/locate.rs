        let mut request = 0;
        let mut status = 0;
        let mut located = None;
        let mut plan = None;
        loop {
            request = k::sw_locate(place.is_some(), request, status, beginning.is_some()).unwrap();
            match request {
                1 | 2 => {
                    let result = match request {
                        1 => exact_session::edit::locate_at_with_design(
                            self.design.app(),place.unwrap(),test_id,property,value,&overlays,design),
                        _ => exact_session::edit::locate_in_with_design(
                            self.design.app(),test_id,property,value,&overlays,design),
                    };
                    status = match &result {
                        Ok(_) => 0,
                        Err(exact_session::edit::Refusal::TargetAt(..)) => 1,
                        Err(exact_session::edit::Refusal::Target(_)) => 2,
                        Err(_) => 3,
                    };
                    located = Some(result);
                }
                3 => return Answer {
                    at:self.at,
                    result:Err(Box::new(located.unwrap().err().unwrap().diagnostic())),
                },
                4 | 5 => {
                    let id = match request {
                        4 => exact_diag::ids::SESSION_NO_TARGET,
                        _ => exact_diag::ids::SESSION_REFUSED,
                    };
                    return self.refused(id,located.unwrap().err().unwrap().message().into())
                }
                6 => exact_static_web::edit_timing::finish(
                    beginning,"locate source literal",
                    serde_json::json!({"source_bytes":located.as_ref().unwrap().as_ref().ok().unwrap().after.len()}),
                ),
                7 => {
                    let edit = located.as_ref().unwrap().as_ref().ok().unwrap();
                    let result = exact_session::edit::mapped_with_design(edit,self.design.selected_design());
                    status = u32::from(result.is_err());
                    plan = Some(result);
                }
                8 => {
                    let refusal=exact_session::edit::compile_refusal(plan.unwrap().err().unwrap(),self.design.app(),None);
                    return self.refused_for(exact_diag::ids::SESSION_REFUSED,refusal.message().into(),"set-style")
                }
                9 => {
                    let edit = located.unwrap().ok().unwrap();
                    let compiled = plan.unwrap().ok().unwrap();
                    return self.answer_edit(record,Candidate::Source(exact_session_host::CheckedStyle {
                        before:&edit.before,after:&edit.after,compiled:&compiled,
                        range:Shift::range(&edit.before,edit.at),selected:false,claim:&||true,
                    }),false)
                }
                _ => unreachable!(),
            }
        }
