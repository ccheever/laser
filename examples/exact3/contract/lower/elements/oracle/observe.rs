        // This negative control still crosses the K boundary. The original
        // method below supplies the answer, discarding the perturbed step.
        if std::env::var("ELEMENT_BYPASS").as_deref()==Ok("prepare_element"){
            let _=element_k::cl_element_step(0,0,0,b"svg",false,0,0,false,false,false,0,0,false,false,0,false).unwrap();
        }
        let result = self.prepare_element(n, parent, arm, order, scope, locals, parent_tag);
        if let Some(path)=std::env::var_os("ELEMENT_CAPTURE") {
            use sha2::{Digest,Sha256};
            use std::io::Write;
            // libtest runs each test on its own named thread. Preserve
            // visit order inside it without imposing cross-test order.
            thread_local! {
                static VISITS:std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
            }
            let sequence=VISITS.with(|c|{let v=c.get(); c.set(v+1); v});
            let current=std::thread::current();
            let test=current.name().unwrap_or("");
            let input=format!("{test:?} {sequence} {n:?} {parent:?} {arm:?} {order} {locals} {parent_tag:?} {} {} {:?} {} {} {} {}",
                self.svg_depth,self.row_depth,self.parent_horizontal_flex,self.parent_positioned,
                self.parent_bounded_column,self.parent_stacks,self.sites.is_some());
            let mut answer=match &result {
                Err(e)=>format!("err {e:?}"),
                Ok(s)=>{
                    let p=self.b.plan();
                    let row=p.node(s.id);
                    let bindings=row.bindings.iter().map(|b|p.binding(b)).collect::<Vec<_>>();
                    let handlers=row.handlers.iter().map(|b|p.handler(b)).collect::<Vec<_>>();
                    let sites=self.sites.as_ref().map(|sites|&sites.nodes[s.id.0 as usize]);
                    format!("ok {:?} {:?} {} {} {} {:?} {:?} {} {} {:?} {:?} {} {row:?} {bindings:?} {handlers:?} {sites:?}",
                        s.id,s.children,s.tag,s.enters,s.positioned,s.button_context,s.menu_parent.map(|p|p as u8),
                        s.bounded,s.stacks,s.horizontal_flex,s.nav_place,s.rows)
                }
            };
            answer.push_str(&format!("{:?}",self.errors));
            let record=format!("{:x}\t{}\t{:x}\n",Sha256::digest(input),if result.is_ok(){"ok"}else{"err"},Sha256::digest(answer));
            #[cfg(test)]
            let path=if self.sharing.meter.wrong_sibling_seed {
                let mut file=path;
                file.push(".seed");
                file
            } else {path};
            std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap().write_all(record.as_bytes()).unwrap();
        }
        let step=result.map_err(|e| native::name_the_fix(n,e))?;
