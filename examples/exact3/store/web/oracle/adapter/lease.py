from pathlib import Path
here=Path(__file__).parent

def change_directory(text,replace,forward):
    text=text[:text.index("#[derive(Default)]\nstruct LeaseRegistry")]+(here/"lease.rs").read_text()+text[text.index("#[derive(Default)]\npub struct Leases"):]
    start=text.index("impl LeasePolicy for Leases")
    end=text.index("/// The browser worker")
    registry=forward(text[start:end],{
        "claim":"""let mut registry=self.0.borrow_mut();
            let lease=if dir.as_os_str().is_empty(){&mut registry.unnamed}
            else {
                let at=registry.find(dir).unwrap_or_else(|i|{
                    registry.named.insert(i,(dir.to_owned(),[0;4]));
                    i
                });
                &mut registry.named[at].1
            };
            if !k::sw_claim(lease,exclusive).unwrap(){return Err(Refusal::Busy)}
            Ok(OpenLease{registry:Rc::downgrade(&self.0),directory:dir.to_owned()})""",
        "exclusive":"""let registry=self.0.borrow();
            if dir.as_os_str().is_empty(){registry.unnamed[1]!=0}
            else{registry.find(dir).is_ok_and(|at|registry.named[at].1[1]!=0)}""",
        "record":"""let mut registry=self.0.borrow_mut();
            assert!(k::sw_record(registry.registered(dir),generation,epoch).unwrap());""",
        "drop":"""let Some(registry)=self.registry.upgrade() else{return};
            let mut registry=registry.borrow_mut();
            let named=!self.directory.as_os_str().is_empty();
            let state=registry.registered(&self.directory);
            match k::sw_release(state,named).unwrap(){
                0=>(),
                1=>{let at=registry.find(&self.directory).unwrap();registry.named.remove(at);},
                _=>unreachable!()
            }
            #[cfg(test)] {drop(registry);checks::next::observe_open("lease released");}"""
    })
    text=text[:start]+registry+text[end:]
    text=text.replace('let published = self.leases.0.borrow_mut().registered(dir).published;', 'let published = *self.leases.0.borrow_mut().registered(dir);')
    text=text.replace('if generation <= published.0 {\n                fence(epoch, published.1)?;', '''if !k::sw_open_fence(generation,epoch,published[2],published[3]).unwrap(){
                return Err(Refusal::Superseded{requested:epoch,recorded:published[3]}.into());''')
    return forward(text,{
        "advance":"""let mut fields=[state.generation,state.epoch,state.log.unwrap_or(0) as u64,state.first];
            if !k::sw_advance(&mut fields,epoch,log.unwrap_or(0) as u64).unwrap(){return Err(Refusal::Full)}
            Ok(Manifest{generation:fields[0],epoch:fields[1],log:log.map(|_|fields[2] as u32),first:fields[3],..state})""",
        "fence":"""if k::sw_fence(requested,recorded).unwrap(){Ok(())}
            else{Err(Refusal::Superseded{requested,recorded})}""",
        "next_number":"u32::try_from(k::sw_next_number(present,next).unwrap()).map_err(|_|Refusal::Full)",
        "requests":"""let n=k::sw_finished(present,live,&mut []).unwrap() as usize;
            let mut finished=vec![0;n];
            if n>0 {assert_eq!(k::sw_finished(present,live,&mut finished).unwrap() as usize,n);}
            Requests{needed:vec![needed],finished}""",
        "append":(here/"append.rs").read_text(),
        "commit":(here/"commit.rs").read_text()
    })
