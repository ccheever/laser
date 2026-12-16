        let mut temps=Vec::new();
        let mut targets=Vec::new();
        for r in &renames {
            let tmp=read_plain(&self.state().join(&r.tmp))?;
            let t=match tmp {
                None=>0, Some(b) if digest(&b)==r.digest=>1, _=>2,
            };
            let d=if t==2 {None} else {read_plain(&self.dir.join(&r.file))?.map(|b|digest(&b))};
            let dest=match d {
                Some(x) if x==r.digest=>2, Some(x) if x==r.before=>1, _=>0
            };
            temps.push(t);
            targets.push(dest);
            let mut action=[0];
            match crate::fs_ffi::cli_fs_recover(&[t],&[dest],&mut action).unwrap() {
                3=>return Err(format!("{} is not the text the journal records for {}; the journal is kept",r.tmp,r.file)),
                4=>return Err(format!("{} has neither its new text nor its temporary file; the journal is kept",r.file)),
                _=>{}
            }
        }
        let mut actions=vec![0;renames.len()];
        let decision=crate::fs_ffi::cli_fs_recover(&temps,&targets,&mut actions).unwrap();
        let selected=|kind:u8|renames.iter().zip(&actions).filter(move |(_,a)|**a==kind).map(|(r,_)|r);
        let pending=selected(1).map(|r|(self.state().join(&r.tmp),r));
        if decision!=0 {
            let moved=selected(2).map(|r|r.file.as_str()).collect::<Vec<_>>();
            if decision==2 {
