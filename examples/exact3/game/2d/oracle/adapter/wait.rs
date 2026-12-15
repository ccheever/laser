        let scope=out.view();
        let mut scopes=self.scopes.borrow_mut();
        let current=scopes.get(&scope);
        let action=crate::g2::g2_wait(next.is_some() && self.shelf.ready(),next.is_some(),removed,
            current.is_some_and(|m|m.contains_key(&id)),
            current.map_or(0,|m|m.len().try_into().unwrap())).unwrap();
        if action&1!=0 { out.update_payload(id,&[0;48]); }
        if action&2!=0 {
            if !scopes.contains_key(&scope) {scopes.insert(scope,OrderedMap::new());}
            scopes.get_mut(&scope).unwrap().insert(id,next.unwrap());
            let shelf=self.shelf.clone();
            out.wait_for_ready(&self.scopes, move || shelf.ready());
        }
        if action&4!=0 { scopes.get_mut(&scope).unwrap().remove(&id); }
        if action&8!=0 {
            scopes.remove(&scope);
            out.cancel_wait(&self.scopes);
        }
