                    let mut row=[0;5];
                    let status=storage(self.sites.k.borrow_mut().slot(0,slot_links,sl.def.0,&mut row))?;
                    match status {
                        0=>{},
                        1=>{
                            let [prev,arm,leaf,caller,present]=row;
                            let caller=(present!=0).then(||ComponentUsesId(caller));
                            out.extend(self.collect_children(None,Some(ArmsId(arm)),leaf,prev,tuple,caller)?);
                        }
                        _=>return Err("invalid snapshot slot link".into()),
                    }
