        let scope=out.view();
        let mut scopes=self.scopes.borrow_mut();
        let (s,i)=crate::sync::seek(&scopes,&scope,0);
        let current=if s==3 { &scopes[i].1[..] } else { &[] };
        let (p,j)=crate::sync::seek(current,&id,0);
        let action=crate::g2::g2_wait(next.is_some() && self.shelf.ready(),next.is_some(),removed,
            p==3,current.len().try_into().unwrap()).unwrap();
        if action&1!=0 { out.update_payload(id,&[0;48]); }
        let edit=crate::g2::g2_wait_edit(action,s==3,p==3).unwrap();
        if edit&1!=0 { scopes.insert(i,(scope,Vec::new())); }
        if edit&2!=0 { scopes[i].1.insert(j,(id,next.unwrap())); }
        if edit&4!=0 { scopes[i].1[j].1=next.unwrap(); }
        if action&2!=0 {
            let shelf=self.shelf.clone();
            out.wait_for_ready(&self.scopes, move || shelf.ready());
        }
        if action&4!=0 { scopes[i].1.remove(j); }
        if action&8!=0 {
            scopes.remove(i);
            out.cancel_wait(&self.scopes);
        }
