            let result=self.eval.eval_in(self.plan, b.expr, frames);
            if k::ce_snapshot_binding_result(cmd[0]==2,result.is_ok(),false,false,false).unwrap()==1 {
                let err=result.unwrap_err();
                self.sites.note(format!("binding {} trapped: {err}", b_id.0))?;
                continue;
            }
            let val=result?;
            match cmd[0] {
                2 => {
                    let prop=bridge::prop_value(b.id,&val);
                    match k::ce_snapshot_binding_result(true,true,prop.is_ok(),false,false).unwrap() {
                        2 => {
                            let (prop,prop_val)=prop.unwrap();
                            let prop_val=bridge::icon_source(self.plan,prop,prop_val);
                            let mut refused=Vec::new();
                            let value=bridge::atom_face_paint(self.plan,prop,prop_val,&mut refused);
                            self.emit(Op::SetProp {id,prop,value})?;
                        }
                        3 => {
                            let reason=prop.err().unwrap();
                            let name=exact_kernel_style::PropId::from_wire(b.id)
                                .map_or("prop",|p|p.name());
                            self.sites.note(format!("binding {} ({name}) invalid: {reason:?}",b_id.0))?;
                        }
                        _ => return Err("invalid binding result".into()),
                    }
                }
